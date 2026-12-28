// `space delete` removes a whole folder, so a name may only ever mean one
// folder inside the profiles folder. (`..` used to mean the user's home.)
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { extractSpace, validName } from "@app/cli/args.ts";
import { spaceCommand, unknownSpace } from "./spaceCommand.ts";

const OUTSIDE = [
  "..",
  ".",
  "../..",
  "..\\x",
  "a/../../b",
  "C:",
  "C:\\Users",
  "/etc",
  ".. ",
  "x.",
  "",
];

test("a name that points outside the profiles folder is refused everywhere", () => {
  // A made-up home, so a broken guard would only empty this.
  const home = mkdtempSync(join(tmpdir(), "regent-profile-"));
  const dir = join(home, "deep", ".regent-profiles");
  mkdirSync(join(dir, "work"), { recursive: true });
  writeFileSync(join(home, "deep", "keep.txt"), "mine");
  for (const name of OUTSIDE.filter((n) => n !== "")) {
    expect([name, spaceCommand(["delete", name, "--force"], dir)]).toEqual([name, 2]);
    expect([name, spaceCommand(["create", name], dir)]).toEqual([name, 2]);
    expect(extractSpace(["-p", name, "status"]).error).toContain("not a profile name");
  }
  expect(existsSync(join(home, "deep", "keep.txt"))).toBe(true);
  expect(existsSync(join(dir, "work"))).toBe(true);
});

test("ordinary names still work", () => {
  for (const name of ["work", "my work", "v1.2", "trabaho-2", "日本"]) {
    expect([name, validName(name)]).toEqual([name, true]);
  }
  const dir = mkdtempSync(join(tmpdir(), "regent-profile-"));
  expect(spaceCommand(["create", "work"], dir)).toBe(0);
  expect(spaceCommand(["delete", "work"], dir)).toBe(1); // asks for --force
  expect(spaceCommand(["delete", "work", "--force"], dir)).toBe(0);
  expect(existsSync(join(dir, "work"))).toBe(false);
});

test("a typo in a profile name makes no new Regent", () => {
  const dir = mkdtempSync(join(tmpdir(), "typo-"));
  mkdirSync(join(dir, "work"));
  expect(unknownSpace("wrok", "status", dir)).toContain("no separate Regent named 'wrok'");
  expect(unknownSpace("wrok", "", dir)).not.toBeNull();
  expect(unknownSpace("work", "status", dir)).toBeNull();
  expect(unknownSpace("", "status", dir)).toBeNull();
  // Asked for in so many words.
  expect(unknownSpace("new", "setup", dir)).toBeNull();
  rmSync(dir, { recursive: true, force: true });
});
