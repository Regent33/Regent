// Once Regent knows a key, only a release list signed with it is installed.
import { afterAll, expect, test } from "bun:test";
import { generateKeyPairSync, sign } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { findInstall, history } from "../data/install.ts";
import { cleanUp } from "../data/updateHarness.ts";
import { MANIFEST_NAME } from "../domain/release.ts";
import { applyUpdate } from "./applyUpdate.ts";
import { installation, manifest, pack, programs, releaseServer, stick } from "./updateFixture.ts";

const servers: { stop(now: boolean): unknown }[] = [];
afterAll(async () => {
  for (const server of servers) await server.stop(true);
  cleanUp();
});

const { publicKey, privateKey } = generateKeyPairSync("ed25519");
const open = publicKey.export({ format: "der", type: "spki" }).subarray(-32).toString("hex");
const signature = (list: string) =>
  `${sign(null, Buffer.from(list), privateKey).toString("hex")}\n`;

const NEW = programs({ version: "0.3.0", schema: 12 });
function offering() {
  const pc = installation();
  const { offer, server, address } = releaseServer("0.3.0", pack(NEW));
  servers.push(server);
  offer.signature = signature(JSON.stringify(offer.list));
  const signers = [{ id: "test", public: open }];
  const context = { ...pc.context, releases: address, signers };
  const update = (archive?: string) =>
    applyUpdate(context, archive ? { yes: true, archive } : { yes: true }).catch(
      (e) => `${e.step}: ${e.message}`,
    );
  return { offer, said: pc.said, update, active: () => history(findInstall(context.where))[0] };
}

test("a signed release is installed, from the net and from a stick", async () => {
  const pc = offering();
  expect(await pc.update()).toBe(true);
  expect(pc.active()).toBe("0.3.0");
  expect(pc.said.join("\n")).toContain("signed by Regent");

  const other = offering();
  const archive = stick("0.3.0", pack(NEW));
  expect(await other.update(archive)).toContain("no signature");
  const list = join(dirname(archive), MANIFEST_NAME);
  writeFileSync(`${list}.sig`, signature(readFileSync(list, "utf8")));
  expect(await other.update(archive)).toBe(true);
});

test("a swapped archive with a list to match is refused before anything is downloaded", async () => {
  const pc = offering();
  const evil = pack([...NEW, { name: "evil.txt", data: "not from Regent" }]);
  Object.assign(pc.offer, { archive: evil, list: manifest("0.3.0", evil) });
  expect(await pc.update()).toContain("isn't signed by Regent");
  expect(pc.active()).toBe("bin");
  expect(pc.offer.asked.filter((path) => path.includes("/v0.3.0/"))).toEqual([]);
});

test("a release that lost its signature is refused", async () => {
  const pc = offering();
  pc.offer.signature = undefined;
  expect(await pc.update()).toContain("no signature");
  expect(pc.active()).toBe("bin");
});
