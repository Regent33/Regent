// `regent keys move` against a real deacon (compiled CLI, sandboxed home;
// harness: setupHarness.ts). Test values only; the live ~/.regent is never read.
import { afterEach, describe, expect, test } from "bun:test";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  deacon,
  exe,
  freshHome,
  full,
  readConfig,
  removeHomes,
  SLOW,
} from "@features/setup/cli/setupHarness.ts";

afterEach(removeHomes);

const GROQ_ON_GENERIC = `model:
  provider: groq
  default: llama-3.3-70b
providers:
  groq:
    kind: groq
    api_key_env: REGENT_API_KEY
    models: [llama-3.3-70b]
`;

function keys(home: string, args: string[]) {
  const env: Record<string, string | undefined> = {
    ...process.env,
    REGENT_HOME: home,
    REGENT_DEACON_PATH: deacon ?? "",
    NO_COLOR: "1",
  };
  // A shell copy of either var would stand in for the seeded .env one.
  for (const k of ["REGENT_API_KEY", "GROQ_API_KEY", "REGENT_PROVIDER"]) delete env[k];
  const r = Bun.spawnSync([exe, "keys", "move", ...args], { env });
  return { code: r.exitCode, out: r.stdout.toString(), err: r.stderr.toString() };
}

describe.skipIf(!full)("keys move (compiled CLI, real deacon)", () => {
  test(
    "groq bound to REGENT_API_KEY: listed, then moved and rebound to GROQ_API_KEY",
    () => {
      const home = freshHome();
      writeFileSync(join(home, "config.yaml"), GROQ_ON_GENERIC);
      writeFileSync(join(home, ".env"), "REGENT_API_KEY=groq-test-value\n");

      const listed = keys(home, []);
      expect(listed.code).toBe(0);
      expect(listed.out).toContain("1. REGENT_API_KEY → GROQ_API_KEY");
      expect(listed.out).not.toContain("groq-test-value");

      const moved = keys(home, ["REGENT_API_KEY", "GROQ_API_KEY"]);
      expect(moved.err).toBe("");
      expect(moved.code).toBe(0);
      expect(moved.out).toContain("groq now reads GROQ_API_KEY");
      expect(moved.out).toContain("REGENT_API_KEY removed");
      expect(moved.out).not.toContain("groq-test-value");
      expect(readConfig(home)).toMatchObject({
        providers: { groq: { api_key_env: "GROQ_API_KEY" } },
      });
      const saved = readFileSync(join(home, ".env"), "utf8");
      expect(saved).toContain("GROQ_API_KEY=groq-test-value");
      expect(saved).not.toContain("REGENT_API_KEY");

      const again = keys(home, ["REGENT_API_KEY", "GROQ_API_KEY"]);
      expect(again.code).toBe(1);
      expect(again.err).toContain("is not a pending key move");
    },
    SLOW,
  );
});
