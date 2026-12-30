import { afterEach, beforeEach, expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, isAbsolute, join } from "node:path";
import { git } from "@features/chat/data/refs.ts";
import { HELPER_FOLDER, openEditor, program } from "./helper.ts";

const WINDOWS = process.platform === "win32";
const before = { cwd: process.cwd(), path: process.env.PATH };
let top = "";

/** A program called `name` in `dir`. It is only looked for, or writes a file. */
function plant(dir: string, name: string): string {
  mkdirSync(dir, { recursive: true });
  const file = join(dir, WINDOWS ? `${name}.cmd` : name);
  const proof = join(top, "ran.txt");
  writeFileSync(file, WINDOWS ? `@echo ran> "${proof}"\r\n` : `#!/bin/sh\necho ran > "${proof}"\n`);
  chmodSync(file, 0o755);
  return file;
}

beforeEach(() => {
  top = realpathSync(mkdtempSync(join(tmpdir(), "regent-helper-")));
  mkdirSync(join(top, "work"));
  process.chdir(join(top, "work"));
});
afterEach(() => {
  process.chdir(before.cwd);
  process.env.PATH = before.path;
  rmSync(top, { recursive: true, force: true });
});

test("a program lying in the folder we stand in is never the one", () => {
  const work = join(top, "work");
  plant(work, "regent-probe");
  plant(join(work, ".venv"), "regent-probe");
  const own = plant(join(top, "tools"), "regent-probe");

  process.env.PATH = [".", "", ".venv", join(work, ".venv")].join(delimiter);
  expect(program("regent-probe")).toBe(join(HELPER_FOLDER, "regent-probe"));

  process.env.PATH = [".", join(work, ".venv"), join(top, "tools")].join(delimiter);
  expect(program("regent-probe")).toBe(own);
  if (WINDOWS) {
    for (const name of ["powershell", "notepad", "explorer.exe", "schtasks", "whoami"])
      expect(program(name).toLowerCase()).toStartWith("c:\\windows\\");
  }
});

test("git is the computer's own, and asks no nested repository", async () => {
  const work = join(top, "work");
  plant(work, "git");
  expect(isAbsolute(program("git"))).toBe(true);
  const settings = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
  const run = (...args: string[]) =>
    Bun.spawnSync([program("git"), ...settings, ...args], { cwd: HELPER_FOLDER });
  run("init", "-q", work);
  run("init", "-q", join(work, "sub"));
  run("-C", join(work, "sub"), "commit", "-qm", "x", "--allow-empty");
  const proof = join(top, "ran.txt").replaceAll("\\", "/");
  run("-C", join(work, "sub"), "config", "core.fsmonitor", `echo ran > '${proof}'; false`);
  run("-C", work, "add", "sub");

  expect(await git(work, ["diff", "--no-color"])).toBe("(nothing)");
  await git(work, ["status", "--short"]);
  expect(await Bun.file(join(top, "ran.txt")).exists()).toBe(false);
  // The control: git by itself does ask it.
  run("-C", work, "status");
  expect(await Bun.file(join(top, "ran.txt")).exists()).toBe(true);
});

test("an editor that lies in the project's own .venv is not the one", async () => {
  const work = join(top, "work");
  plant(join(work, ".venv"), "regent-probe");
  process.env.PATH = [join(work, ".venv"), before.path].join(delimiter);
  expect(openEditor("regent-probe").status).not.toBe(0);
  expect(await Bun.file(join(top, "ran.txt")).exists()).toBe(false);
  // The control: one outside the project runs.
  plant(join(top, "tools"), "regent-probe");
  process.env.PATH = [join(top, "tools"), before.path].join(delimiter);
  expect(openEditor("regent-probe").status).toBe(0);
  expect(await Bun.file(join(top, "ran.txt")).exists()).toBe(true);
});

test("git starts no filter that the project's settings name", async () => {
  const work = join(top, "work");
  const run = (...args: string[]) =>
    Bun.spawnSync([program("git"), "-C", work, ...args], { cwd: HELPER_FOLDER });
  Bun.spawnSync([program("git"), "init", "-q", work], { cwd: HELPER_FOLDER });
  writeFileSync(join(work, ".gitattributes"), "*.txt filter=x\n");
  writeFileSync(join(work, "a.txt"), "one\n");
  run("add", ".");
  expect(await git(work, ["status", "--short"])).toContain("a.txt");

  const proof = join(top, "ran.txt").replaceAll("\\", "/");
  run("config", "filter.x.clean", `echo ran > '${proof}'; cat`);
  writeFileSync(join(work, "a.txt"), "two\n");
  await expect(git(work, ["diff", "--no-color"])).rejects.toThrow("filter.x.clean");
  await expect(git(work, ["status", "--short"])).rejects.toThrow("filter.x.clean");
  expect(await Bun.file(proof).exists()).toBe(false);
  // The control: git by itself does start it.
  run("diff");
  expect(await Bun.file(proof).exists()).toBe(true);
});
