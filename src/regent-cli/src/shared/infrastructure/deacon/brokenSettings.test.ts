import { afterAll, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { brokenSettings } from "./brokenSettings.ts";

const home = mkdtempSync(join(tmpdir(), "regent-broken-"));
const file = join(home, "config.yaml");
afterAll(() => rmSync(home, { recursive: true, force: true }));

test("a broken config.yaml is named, with the line and what to do", () => {
  const said = brokenSettings(
    home,
    "D:\\x\\regent-deacon.exe: fatal: yaml: did not find expected key at line 4 column 2, while parsing a block mapping",
  );
  expect(said).toContain(`${file}, line 4`);
  expect(said).toContain("did not find expected key, while parsing a block mapping");
  expect(said).not.toContain("deacon");
});

test("a setting nobody knows gets the line it is on, not a list of all there are", () => {
  writeFileSync(file, "model:\n  default: x\nmodell: 3\n");
  const said = brokenSettings(
    home,
    "fatal: yaml: unknown field `modell`, expected one of `a`, `b`",
  );
  expect(said).toContain(`${file}, line 3`);
  expect(said).toContain("unknown field `modell`\n");
});

test("any other reason is not about the settings", () => {
  expect(brokenSettings(home, "spawn error: ENOENT")).toBeUndefined();
});
