import { afterAll, expect, test } from "bun:test";
import { existsSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { findInstall, history } from "../data/install.ts";
import { cleanUp } from "../data/updateHarness.ts";
import { applyUpdate } from "./applyUpdate.ts";
import { rollBack } from "./rollBack.ts";
import { installation, pack, programs, setSchema, snapshot, stick } from "./updateFixture.ts";

afterAll(cleanUp);

/** Regent 0.2.0 from the installer, updated to each version in turn. */
async function updated(...steps: Parameters<typeof programs>[0][]) {
  const pc = installation();
  for (const step of steps) {
    const archive = stick(step.version, pack(programs(step)));
    await applyUpdate(pc.context, { archive, yes: true });
  }
  const active = () => history(findInstall(pc.context.where));
  return { ...pc, active };
}
const V3 = { version: "0.3.0", schema: 12 };
const V4 = { version: "0.4.0", schema: 12 };

test("goes back one version at a time and deletes nothing", async () => {
  const pc = await updated(V3, V4);
  const before = snapshot(pc.home);
  await rollBack(pc.context);
  expect(pc.active()).toEqual(["0.3.0", "bin"]);
  expect(pc.said.at(-1)).toContain("0.3.0");
  await rollBack(pc.context);
  expect(pc.active()).toEqual(["bin"]);
  await expect(rollBack(pc.context)).rejects.toThrow("no earlier version");
  expect(readdirSync(pc.versions)).toContain("0.4.0");
  expect(snapshot(pc.home)).toEqual(before);
});

test("after going back, the newer version can be installed again without a download", async () => {
  const pc = await updated(V3);
  await rollBack(pc.context);
  const archive = stick("0.3.0", pack(programs(V3)));
  expect(await applyUpdate(pc.context, { archive })).toBe(true);
  expect(pc.active()).toEqual(["0.3.0", "bin"]);
});

test("skips a version whose folder is gone", async () => {
  const pc = await updated(V3, V4);
  rmSync(join(pc.versions, "0.3.0"), { recursive: true });
  await rollBack(pc.context);
  expect(pc.active()).toEqual(["bin"]);
});

test("without an update there is nothing to go back to, and no folder is made", async () => {
  const pc = installation();
  await expect(rollBack(pc.context)).rejects.toThrow("no earlier version");
  expect(existsSync(pc.versions)).toBe(false);
});

test("doesn't put an older version on a database or settings it can't read", async () => {
  const pc = await updated({ version: "0.3.0", schema: 13 });
  // Before the new version ran, the database still has the old format.
  await rollBack(pc.context);
  await applyUpdate(pc.context, { archive: stick("0.3.0", pack(programs(V3))) });

  setSchema(pc.home, 13); // now it ran
  const error = await rollBack(pc.context).catch((e) => e);
  expect(error.message).toContain("format 13");
  expect(error.todo).toContain(join(pc.home, "update", "backups"));
  expect(error.todo).toContain("state.db-wal");
  expect(pc.active()).toEqual(["0.3.0", "bin"]);
});
