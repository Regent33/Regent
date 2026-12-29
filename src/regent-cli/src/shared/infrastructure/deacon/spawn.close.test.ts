import { expect, test } from "bun:test";
import { type ChildProcess, spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Writable } from "node:stream";
import { closeChild } from "./spawn.ts";

/** A stand-in for the engine, started the way the real one is. */
function engine(script: string): ChildProcess & { stdin: Writable } {
  return spawn(process.execPath, ["-e", script], {
    stdio: ["pipe", "pipe", "pipe"],
    detached: true,
    windowsHide: true,
  }) as ChildProcess & { stdin: Writable };
}

const until = async (done: () => boolean): Promise<boolean> => {
  for (let i = 0; i < 100 && !done(); i++) await Bun.sleep(50);
  return done();
};

test("nobody waits for an engine that is still learning, and it gets to finish", async () => {
  const dir = mkdtempSync(join(tmpdir(), "regent-close-"));
  const learned = join(dir, "learned");
  const child = engine(`
    console.log("ready");
    process.stdin.resume().on("end", async () => {
      await Bun.sleep(900);
      await Bun.write(${JSON.stringify(learned)}, "x");
      process.exit(0);
    });`);
  await new Promise((resolve) => child.stdout?.once("data", resolve));

  const began = performance.now();
  await closeChild(child, child.stdin, true);
  expect(performance.now() - began).toBeLessThan(700);
  expect(existsSync(learned)).toBe(false);
  expect(await until(() => existsSync(learned))).toBe(true);
  rmSync(dir, { recursive: true, force: true });
});

test("one that never said a word is ended", async () => {
  const child = engine("setInterval(() => {}, 1000)");
  await closeChild(child, child.stdin, false);
  expect(await until(() => child.exitCode !== null || child.signalCode !== null)).toBe(true);
}, 10_000);
