import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crashLine, keepCrash } from "./crashLog.ts";

test("a crash is one line, without anything that looks like a key", () => {
  const error = new Error("refused: sk-or-v1-0123456789abcdef");
  const line = crashLine(error, new Date("2026-12-27T14:00:00Z"));
  expect(line).toStartWith("2026-12-27T14:00:00.000Z ERROR regent::cli: Error: refused: [hidden]");
  expect(line.trimEnd()).not.toContain("\n");
});

test("it is added to the terminal's own log, and a home that can't be written is no second crash", () => {
  const home = mkdtempSync(join(tmpdir(), "regent-crash-"));
  keepCrash(home, "one");
  keepCrash(home, "two");
  expect(readFileSync(join(home, "logs", "cli.log"), "utf8").split("\n")).toHaveLength(3);
  rmSync(home, { recursive: true, force: true });
  expect(() => keepCrash("\0", "three")).not.toThrow();
});
