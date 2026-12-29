import { afterEach, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { markOwn, OWN, ownFolder, typedFolder, whyNot } from "./ownFolder.ts";

const made: string[] = [];
const folder = (...files: string[]) => {
  const dir = mkdtempSync(join(tmpdir(), "own-"));
  made.push(dir);
  for (const file of files) writeFileSync(join(dir, file), "x");
  return dir;
};
afterEach(() => {
  for (const dir of made.splice(0)) rmSync(dir, { recursive: true, force: true });
});

test("a folder with my files in it is never his: he gets one inside", () => {
  const mine = folder("thesis.docx", "config.yaml");
  expect(ownFolder(mine, "/usual")).toBe(join(mine, "Regent"));
  // Not even when that one is taken as well.
  mkdirSync(join(mine, "Regent"));
  writeFileSync(join(mine, "Regent", "photo.jpg"), "x");
  expect(ownFolder(mine, "/usual")).toBe(join(mine, "Regent", "Regent"));
});

test("an empty folder, a new one, his old one and the usual one stay as picked", () => {
  const empty = folder();
  const his = folder("state.db", "notes.txt");
  const usual = folder("bin");
  expect(ownFolder(empty, usual)).toBe(empty);
  expect(ownFolder(join(empty, "new"), usual)).toBe(join(empty, "new"));
  expect(ownFolder(his, usual)).toBe(his);
  expect(ownFolder(usual, usual)).toBe(usual);
});

test("only a folder that was empty is marked for the uninstaller", () => {
  const empty = folder();
  const his = folder("state.db", "notes.txt");
  markOwn(empty);
  markOwn(his);
  expect(existsSync(join(empty, OWN))).toBe(true);
  expect(existsSync(join(his, OWN))).toBe(false);
  expect(ownFolder(empty, "/usual")).toBe(empty);
});

// Setup ended in a page of our own source when the folder could not be made.
test("a folder that can't be made is one plain sentence; trying leaves nothing behind", () => {
  const mine = folder("a-file");
  expect(whyNot(join(mine, "a-file", "Regent"))).toBe(
    `This folder can't be made: ${join(mine, "a-file", "Regent")}`,
  );
  expect(whyNot(join(mine, "new", "Regent"))).toBeUndefined();
  expect(readdirSync(mine)).toEqual(["a-file"]);
  expect(whyNot(mine)).toBeUndefined();
  expect(existsSync(mine)).toBe(true);
});

test("what is typed becomes a whole path", () => {
  expect(typedFolder("~/Regent", "/usual")).toBe(join(homedir(), "Regent"));
  expect(typedFolder("  ", "/usual")).toBe("/usual");
  expect(typedFolder("things", "/usual")).toBe(resolve("things"));
});
