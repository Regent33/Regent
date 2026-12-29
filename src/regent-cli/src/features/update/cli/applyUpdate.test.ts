import { afterAll, describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { findInstall, history, takeLock } from "../data/install.ts";
import { cleanUp } from "../data/updateHarness.ts";
import { applyUpdate } from "./applyUpdate.ts";
import type { UpdateContext } from "./context.ts";
import {
  ASSET,
  installation,
  leftovers,
  manifest,
  pack,
  programs,
  releaseServer,
  snapshot,
  stick,
} from "./updateFixture.ts";

const servers: { stop(now: boolean): unknown }[] = [];
afterAll(async () => {
  for (const server of servers) await server.stop(true);
  cleanUp();
});

const NEW = { version: "0.3.0", schema: 12 };
function offering(archive = pack(programs(NEW)), version = NEW.version, schema?: number) {
  const pc = installation(schema);
  const { offer, server, address } = releaseServer(version, archive);
  servers.push(server);
  const context: UpdateContext = { ...pc.context, releases: address };
  const active = () => history(findInstall(context.where));
  const text = () => pc.said.join("\n");
  return { ...pc, offer, context, active, text };
}
const yes = { yes: true };

/** Nothing about the installation or the data changed, and nothing is left lying around. */
async function refused(pc: ReturnType<typeof offering>, says: string, options = yes) {
  const before = snapshot(pc.home);
  const error = await applyUpdate(pc.context, options).catch((e) => e);
  expect(`${error?.message}`).toContain(says);
  expect(error.step).toBeString();
  expect(error.todo).toBeString();
  expect(snapshot(pc.home)).toEqual(before);
  expect(pc.active()).toEqual(["bin"]);
  expect(leftovers(pc.versions)).toEqual([]);
  return error;
}

describe("regent update --apply", () => {
  test("installs a good release beside the old one and leaves old files and data alone", async () => {
    const pc = offering();
    const before = snapshot(pc.home);
    expect(await applyUpdate(pc.context, yes)).toBe(true);
    expect(pc.active()).toEqual(["0.3.0", "bin"]);
    const added = readdirSync(join(pc.versions, "0.3.0")).sort();
    expect(added).toEqual(
      programs(NEW)
        .map((p) => p.name)
        .sort(),
    );
    expect(leftovers(pc.versions)).toEqual([]);
    const after = snapshot(pc.home);
    for (const [file, hash] of Object.entries(before)) {
      if (!file.endsWith("regent.cmd")) expect([file, after[file]]).toEqual([file, hash]);
    }
    expect(pc.offer.asked).toEqual([
      "/releases/latest/download/regent-manifest.json",
      `/releases/download/v0.3.0/${ASSET}`,
    ]);
    expect(pc.text()).toContain("Signature: not available");
    expect(pc.text()).toContain("--rollback");
  });

  test("the first time it explains what will happen, and stops without a yes", async () => {
    const pc = offering();
    const before = snapshot(pc.home);
    expect(await applyUpdate(pc.context, {})).toBe(false);
    expect(snapshot(pc.home)).toEqual(before);
    expect(existsSync(pc.versions)).toBe(false);
    for (const part of [pc.versions, pc.bin, "--rollback", "--yes"])
      expect(pc.text()).toContain(part);
    expect(pc.offer.asked).toHaveLength(1);

    let question = "";
    const ask = async (text: string) => {
      question = text;
      return true;
    };
    expect(await applyUpdate({ ...pc.context, ask }, {})).toBe(true);
    expect(question).not.toBe("");
  });

  test("the second update needs no question and keeps every version", async () => {
    const pc = offering();
    await applyUpdate(pc.context, yes);
    const next = stick("0.4.0", pack(programs({ version: "0.4.0", schema: 12 })));
    const context = { ...pc.context, running: "0.3.0" };
    expect(await applyUpdate(context, { archive: next })).toBe(true);
    expect(pc.active()).toEqual(["0.4.0", "0.3.0", "bin"]);
    expect(existsSync(join(pc.versions, "0.3.0"))).toBe(true);
  });

  test("does nothing when the newest version is active, and never goes down", async () => {
    const pc = offering();
    expect(await applyUpdate({ ...pc.context, running: "0.3.0" }, yes)).toBe(true);
    expect(pc.text()).toContain("newest");
    expect(pc.active()).toEqual(["bin"]);
    const newer = { ...pc.context, running: "0.10.0" };
    await expect(applyUpdate(newer, yes)).rejects.toThrow("older than");
    expect(pc.offer.asked.filter((path) => path.endsWith(ASSET))).toEqual([]);
  });

  test("refuses a wrong checksum, a wrong size and a name that isn't on the list", async () => {
    for (const [extra, says] of [
      [{ sha256: "0".repeat(64) }, "SHA-256"],
      [{ size: 10 }, "larger"],
      [{ size: 9_999_999 }, "stopped early"],
      [{ name: "regent-other.zip" }, "official name"],
    ] as const) {
      const pc = offering();
      pc.offer.list = manifest("0.3.0", pc.offer.archive, extra);
      await refused(pc, says);
    }
  });

  test("refuses bad archives even when their checksum is right", async () => {
    for (const [item, says] of [
      [{ name: "../regent-evil", data: "x" }, "outside"],
      [{ name: "/regent-evil", data: "x" }, "outside"],
      [{ name: "regent-gateway", type: "2" }, "link"],
      [{ name: "regent-gateway", data: "x", claims: 4_000_000_000 }, "too large"],
      [{ name: "readme.html", data: "x" }, "doesn't belong"],
    ] as const) {
      await refused(offering(pack([...programs(NEW), item])), says);
    }
  });

  test("a release that is removed, or a network that isn't there, changes nothing", async () => {
    const gone = offering();
    gone.offer.list = manifest("0.3.1", gone.offer.archive); // its archive answers 404
    await refused(gone, "404");
    const offline = offering();
    const error = await refused(
      { ...offline, context: installationOf(offline) },
      "can't be reached",
    );
    expect(error.todo).toContain("--archive");
  });

  test("a new version that doesn't start, or says another number, isn't installed", async () => {
    await refused(offering(pack(programs({ ...NEW, broken: "a library is missing" }))), "library");
    await refused(offering(pack(programs({ version: "0.2.9", schema: 12 }))), "0.2.9");
    const settings = offering(pack(programs({ ...NEW, rejects: "mine" })));
    await refused(settings, "unknown field mine");
  });

  test("copies the database before a release that changes its format", async () => {
    const pc = offering(pack(programs({ version: "0.3.0", schema: 13 })));
    await applyUpdate(pc.context, yes);
    const saved = join(pc.home, "update", "backups");
    const [folder = ""] = readdirSync(saved);
    expect(readdirSync(join(saved, folder)).sort()).toEqual(["config.yaml", "state.db"]);
    expect(pc.text()).toContain(folder);
  });

  test("refuses a format change when the database can't be copied", async () => {
    const pc = offering(pack(programs({ version: "0.3.0", schema: 13 })));
    await Bun.write(join(pc.home, "update"), "a file where the folder has to go");
    await refused(pc, "state.db");
  });

  test("refuses a release that is older than the database", async () => {
    await refused(
      offering(pack(programs({ version: "0.3.0", schema: 11 })), "0.3.0", 12),
      "newer Regent",
    );
  });

  test("two updates at once: one works, the other says so", async () => {
    const pc = offering();
    const results = await Promise.allSettled([
      applyUpdate(pc.context, yes),
      applyUpdate(pc.context, yes),
    ]);
    expect(results.filter((r) => r.status === "fulfilled")).toHaveLength(1);
    const [lost] = results.filter((r) => r.status === "rejected");
    expect(String(lost?.reason)).toContain("another update");
    expect(pc.active()).toEqual(["0.3.0", "bin"]);
    takeLock(pc.versions)();
  });

  test("goes on after an update that was killed halfway", async () => {
    const pc = offering();
    await Bun.write(join(pc.versions, "0.3.0.staging", "regent-half"), "x");
    await Bun.write(join(pc.versions, "0.3.0.download", ASSET), "x");
    expect(await applyUpdate(pc.context, yes)).toBe(true);
    expect(leftovers(pc.versions)).toEqual([]);

    // Killed between the rename and the switch: the unpacked version is used.
    rmSync(join(pc.versions, "current"));
    const asked = pc.offer.asked.length;
    expect(await applyUpdate(pc.context, yes)).toBe(true);
    expect(pc.offer.asked.slice(asked)).toHaveLength(1);
    expect(pc.active()[0]).toBe("0.3.0");
  });
});

const installationOf = (pc: { context: UpdateContext }): UpdateContext => ({
  ...pc.context,
  releases: "http://127.0.0.1:9/releases",
});

describe("regent update --archive", () => {
  test("installs from a folder without any network", async () => {
    const pc = installation();
    const archive = stick("0.3.0", pack(programs(NEW)));
    expect(await applyUpdate(pc.context, { archive, yes: true })).toBe(true);
    expect(history(findInstall(pc.context.where))).toEqual(["0.3.0", "bin"]);
    expect(existsSync(archive)).toBe(true);
  });

  test("makes the same checks", async () => {
    const good = pack(programs(NEW));
    const changed = stick("0.3.0", good);
    await Bun.write(changed, pack(programs({ version: "0.3.0", schema: 1 })));
    const alone = stick("0.3.0", good);
    rmSync(join(alone, "..", "regent-manifest.json"));
    for (const [archive, says] of [
      [changed, ""],
      [stick("0.3.0", good, "regent-renamed.zip"), "regent-renamed.zip"],
      [alone, "regent-manifest.json"],
      [stick("0.1.0", good), "older than"],
    ] as const) {
      const pc = installation();
      const before = snapshot(pc.home);
      await expect(applyUpdate(pc.context, { archive, yes: true })).rejects.toThrow(says);
      expect(snapshot(pc.home)).toEqual(before);
      expect(readFileSync(archive).length).toBeGreaterThan(0);
    }
  });
});
