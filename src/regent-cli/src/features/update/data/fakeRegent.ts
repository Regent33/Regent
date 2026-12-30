// Puts stand-ins for both Regent programs in a folder, for the update tests.
import { copyFileSync, existsSync, linkSync } from "node:fs";
import { join } from "node:path";
import type { FakeFacts } from "./fakeProgram.ts";
import { put, temp } from "./updateHarness.ts";

const EXE = process.platform === "win32" ? ".exe" : "";
export const CLI = `regent-cli${EXE}`;
export const ENGINE = `regent-deacon${EXE}`;
let compiled: string | undefined;

/** Compiled once for each test file; every copy is a hard link to it. */
export function fakeProgram(): string {
  if (compiled && existsSync(compiled)) return compiled;
  const out = join(temp(), `fake${EXE}`);
  const source = join(import.meta.dir, "fakeProgram.ts");
  const r = Bun.spawnSync([process.execPath, "build", "--compile", source, "--outfile", out]);
  if (r.exitCode !== 0) throw new Error(r.stderr.toString());
  compiled = out;
  return out;
}

/** Puts both programs and their facts in `dir`, as an installer would. */
export function fakeCopy(dir: string, facts: FakeFacts): string {
  put(dir, "regent-facts", JSON.stringify(facts));
  for (const name of [CLI, ENGINE]) {
    try {
      linkSync(fakeProgram(), join(dir, name));
    } catch {
      copyFileSync(fakeProgram(), join(dir, name)); // another drive
    }
  }
  return dir;
}
