// `regent keys lock | set | unlock` through the CLI's source and the real
// engine. A temporary home and made-up values; the live ~/.regent is never
// read. `REGENT_TEST_DEACON` points at an engine built somewhere else.
import { afterEach, describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deacon, freshHome, removeHomes, SLOW } from "@features/setup/cli/setupHarness.ts";

afterEach(removeHomes);

const engine = process.env.REGENT_TEST_DEACON ?? deacon;
const cliRoot = join(import.meta.dir, "../../../..");

function keys(home: string, args: string[], stdin = "") {
  const r = Bun.spawnSync([process.execPath, "run", "src/main.tsx", "keys", ...args], {
    cwd: cliRoot,
    env: { ...process.env, REGENT_HOME: home, REGENT_DEACON_PATH: engine, NO_COLOR: "1" },
    stdin: new TextEncoder().encode(stdin),
  });
  return { code: r.exitCode, said: r.stdout.toString() + r.stderr.toString() };
}

describe.skipIf(process.platform !== "win32" || !engine)("keys lock (real engine)", () => {
  test(
    "locks, saves a new key locked, and gives the same file back",
    () => {
      const home = freshHome();
      const file = join(home, ".env");
      const text = () => readFileSync(file, "utf8");
      const plain = "# mine\nGROQ_API_KEY=made-up-one\nREGENT_WHISPER_LANG=en\n";
      writeFileSync(file, plain);

      const locked = keys(home, ["lock"]);
      expect(locked.said).toContain("1 locked: GROQ_API_KEY");
      expect(locked.code).toBe(0);
      expect(text()).not.toContain("made-up");
      expect(text()).toContain("REGENT_WHISPER_LANG=en");
      expect(readdirSync(home)).toEqual([".env"]);

      const saved = keys(home, ["set", "EXA_API_KEY", "--stdin"], "made-up-exa\n");
      expect(saved.code).toBe(0);
      expect(text()).toContain("EXA_API_KEY=enc:v1:");
      expect(text()).not.toContain("made-up");
      expect(keys(home, ["list"]).said).toContain("set (locked)");

      expect(keys(home, ["unlock"]).code).toBe(0);
      expect(text()).toBe(`${plain}EXA_API_KEY=made-up-exa\n`);
      expect(readdirSync(home)).toEqual([".env"]);
    },
    SLOW,
  );
});
