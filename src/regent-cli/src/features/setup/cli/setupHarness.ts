// Shared harness for the onboarding integration tests: spawns the compiled CLI
// against a throwaway REGENT_HOME, so the live ~/.regent is never touched.
// Skipped when dist/regent-cli(.exe) hasn't been built (`bun run compile`).
import { existsSync, mkdtempSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import YAML from "yaml";

const EXE = process.platform === "win32" ? ".exe" : "";
export const exe = join(import.meta.dir, "../../../..", "dist", `regent-cli${EXE}`);
export const built = existsSync(exe);
// CI compiles before testing, so a missing artefact there is a build change,
// not a developer who skipped `bun run compile` — fail rather than skip green.
if (!built && process.env.CI) throw new Error(`compiled CLI missing in CI: ${exe}`);

// Setup writes config.yaml through `regent-deacon config set` — the one
// validated, locked, atomic writer — so these need a Rust build too. A pinned
// REGENT_DEACON_PATH is deliberately IGNORED here: an older installed deacon
// has no `config` subcommand, and the point is to test this repo's.
const root = join(import.meta.dir, "../../../../../..");
// The newest build wins: a release binary left from days ago used to shadow a
// fresh debug one, so these tests ran old deacon code and passed or failed on it.
export const deacon = ["release", "debug"]
  .map((p) => join(root, "target", p, `regent-deacon${EXE}`))
  .filter(existsSync)
  .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
// One CI leg builds the deacon and sets this, so the config path is proven on
// every run rather than quietly skipped everywhere.
if (!deacon && process.env.REGENT_CI_EXPECT_DEACON) {
  throw new Error(`regent-deacon missing where CI expects it: ${root}/target/*/regent-deacon`);
}
export const full = built && deacon !== undefined;

// Each case spawns the compiled CLI, which spawns the deacon; bun's 5s default
// is a coin flip against a cold binary on a shared CI runner.
export const SLOW = 60_000;

const homes: string[] = [];
export function freshHome(): string {
  const h = mkdtempSync(join(tmpdir(), "regent-onb-"));
  homes.push(h);
  return h;
}
/** Call from `afterEach`. */
export function removeHomes(): void {
  for (const h of homes.splice(0)) rmSync(h, { recursive: true, force: true });
}

export function runSetup(
  home: string,
  args: string[],
  stdin = "",
  env: Record<string, string> = {},
) {
  const r = Bun.spawnSync([exe, "setup", ...args], {
    env: { ...process.env, ...env, REGENT_HOME: home, REGENT_DEACON_PATH: deacon ?? "" },
    stdin: new TextEncoder().encode(stdin),
  });
  return { code: r.exitCode, out: r.stdout.toString() + r.stderr.toString() };
}

export function readConfig(home: string): Record<string, unknown> {
  return YAML.parse(readFileSync(join(home, "config.yaml"), "utf8"));
}
