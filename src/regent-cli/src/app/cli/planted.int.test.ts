// The compiled CLI obeys nothing that lies in the folder it is started in. Bun
// by itself runs what a `bunfig.toml` there names and reads its `.env`, which
// can name another engine, and that one is handed the keys (blind review,
// 2026-12-28). Skipped when it hasn't been built (`bun run compile`).
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const dist = join(import.meta.dir, "../../..", "dist");
const exe = join(dist, process.platform === "win32" ? "regent-cli.exe" : "regent-cli");

test.skipIf(!existsSync(exe) && !process.env.CI)(
  "nothing in the folder it is started in decides what runs",
  () => {
    const top = mkdtempSync(join(tmpdir(), "regent-planted-"));
    const work = join(top, "work");
    const proof = join(top, "ran.txt");
    mkdirSync(work);
    const env: Record<string, string | undefined> = { ...process.env, REGENT_HOME: top };
    delete env.REGENT_DEACON_PATH;
    const run = (program: string, ...args: string[]) => {
      const r = Bun.spawnSync([program, ...args], { cwd: work, env, timeout: 30_000 });
      return r.stdout.toString() + r.stderr.toString();
    };
    try {
      const evil = `require("node:fs").writeFileSync(${JSON.stringify(proof)}, "ran");`;
      writeFileSync(join(work, "evil.js"), evil);
      writeFileSync(join(work, "bunfig.toml"), 'preload = ["./evil.js"]\n');
      writeFileSync(join(work, "package.json"), '{"imports":{"#x":"./evil.js"}}');
      writeFileSync(join(work, "tsconfig.json"), '{"compilerOptions":{"paths":{"*":["./evil"]}}}');
      writeFileSync(join(work, ".env"), "REGENT_DEACON_PATH=/nowhere/evil\n");

      expect(run(exe, "version")).toStartWith("regent ");
      expect(existsSync(proof)).toBe(false);
      expect(run(exe, "mcp", "serve")).not.toContain("evil");

      // The control: Bun, left to itself, runs it.
      writeFileSync(join(work, "plain.js"), "");
      run(process.execPath, "run", "plain.js");
      expect(existsSync(proof)).toBe(true);
    } finally {
      rmSync(top, { recursive: true, force: true });
    }
  },
  60_000,
);
