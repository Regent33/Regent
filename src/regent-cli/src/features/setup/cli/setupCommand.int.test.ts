// Integration tests for the first-run onboarding wizard (harness: setupHarness.ts).
import { afterEach, describe, expect, test } from "bun:test";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import YAML from "yaml";
import {
  built,
  deacon,
  freshHome,
  full,
  readConfig,
  removeHomes,
  runSetup,
  SLOW,
} from "./setupHarness.ts";

afterEach(removeHomes);

describe.skipIf(!built)("onboarding wizard — rejections (no deacon needed)", () => {
  test(
    "unknown provider is rejected with exit 1 and writes nothing",
    () => {
      const home = freshHome();
      const { code, out } = runSetup(home, ["--provider", "notreal"]);
      expect(code).toBe(1);
      expect(out).toContain("unknown provider");
      expect(existsSync(join(home, "config.yaml"))).toBe(false);
    },
    SLOW,
  );
});

describe.skipIf(!built)("a folder that can't be made", () => {
  test(
    "is one plain sentence, not a page of our source",
    () => {
      const file = join(freshHome(), "a-file");
      writeFileSync(file, "x");
      const { code, out } = runSetup(join(file, "Regent"), ["--provider", "ollama"]);
      expect(code).toBe(1);
      expect(out.trim().split("\n")).toHaveLength(1);
      expect(out).toContain("can't be made");
    },
    SLOW,
  );
});

describe.skipIf(!full)("onboarding wizard (compiled CLI, sandboxed home)", () => {
  test(
    "with nobody to ask and nothing said, it changes nothing",
    () => {
      const home = freshHome();
      expect(runSetup(home, [], "\n\n\n\n").code).toBe(2);
      expect(existsSync(join(home, "config.yaml"))).toBe(false);
    },
    SLOW,
  );

  test(
    "a provider alone gets its recommended model",
    () => {
      const home = freshHome();
      const { code, out } = runSetup(home, ["--provider", "anthropic"]);
      expect(code).toBe(0);
      // Saved, but not "complete": without its key Regent can't answer.
      expect(out).not.toContain("Setup complete");
      expect(out).toContain("regent keys set ANTHROPIC_API_KEY --stdin");
      const cfg = readConfig(home) as { model: { provider: string; default: string } };
      expect(cfg.model.provider).toBe("anthropic");
      expect(cfg.model.default).toBe("claude-sonnet-5-5");
      expect(existsSync(join(home, ".env"))).toBe(false); // no key → no .env
    },
    SLOW,
  );

  test(
    "flag-driven run is fully non-interactive (ollama needs no key)",
    () => {
      const home = freshHome();
      const { code } = runSetup(home, ["--provider", "ollama", "--model", "llama3.2"]);
      expect(code).toBe(0);
      const cfg = readConfig(home) as { model: { provider: string; default: string } };
      expect(cfg.model.provider).toBe("ollama");
      expect(cfg.model.default).toBe("llama3.2");
    },
    SLOW,
  );

  test(
    "every self-hosted OpenAI-compatible provider is key-optional",
    () => {
      const home = freshHome();
      const { code, out } = runSetup(home, [
        "--provider",
        "lmstudio",
        "--model",
        "local-model",
        "--base-url",
        "http://localhost:9",
      ]);
      // Nothing answers there, on whichever computer this runs.
      expect(code).toBe(0);
      expect(out).toContain("the server doesn't");
      expect(out).toContain("not needed");
      expect(existsSync(join(home, ".env"))).toBe(false);
      expect(readConfig(home)).toMatchObject({
        model: {
          provider: "lmstudio",
          default: "local-model",
          base_url: "http://localhost:9",
        },
        providers: {
          lmstudio: {
            kind: "lmstudio",
            base_url: "http://localhost:9",
            api_key_env: "",
            models: ["local-model"],
          },
        },
        agents_defaults: {
          primary: { provider: "lmstudio", model: "local-model" },
        },
      });
    },
    SLOW,
  );

  test(
    "a command-line setup secret is rejected before anything is written",
    () => {
      const home = freshHome();
      const { code, out } = runSetup(home, [
        "--provider",
        "anthropic",
        "--model",
        "claude-sonnet-4-6",
        "--key",
        "visible-in-history",
      ]);
      expect(code).toBe(2);
      expect(out).toContain("do not put secrets in command history");
      expect(existsSync(join(home, ".env"))).toBe(false);
      expect(existsSync(join(home, "config.yaml"))).toBe(false);
    },
    SLOW,
  );

  test(
    "re-running setup switches provider but preserves unrelated config keys",
    () => {
      const home = freshHome();
      runSetup(home, ["--provider", "anthropic", "--model", "claude-sonnet-4-6"]);
      const before = readConfig(home);
      before.cron = { tick_interval_secs: 99 }; // unrelated key a user/deacon added
      writeFileSync(join(home, "config.yaml"), YAML.stringify(before));
      const { code } = runSetup(home, ["--provider", "ollama", "--model", "llama3.2"]);
      expect(code).toBe(0);
      const after = readConfig(home) as {
        model: { provider: string };
        cron: { tick_interval_secs: number };
      };
      expect(after.model.provider).toBe("ollama");
      expect(after.cron.tick_interval_secs).toBe(99);
    },
    SLOW,
  );

  // The bug this replaced: setup parsed config.yaml itself and, on a parse
  // error, "started fresh" — one bad line and re-running setup silently
  // replaced the whole file, providers and all. Byte-for-byte equality is the
  // assertion, because anything less would pass if setup rewrote it "helpfully".
  test(
    "a malformed config.yaml is reported, not overwritten",
    () => {
      const home = freshHome();
      const path = join(home, "config.yaml");
      const broken = "model:\n  provider: anthropic\n    default: oops\nproviders: {\n";
      writeFileSync(path, broken);
      const { code, out } = runSetup(home, ["--provider", "ollama", "--model", "llama3.2"]);
      expect(code).toBe(1);
      expect(out).toContain("not valid YAML");
      expect(readFileSync(path, "utf8")).toBe(broken);
      expect(existsSync(join(home, ".setup-done"))).toBe(false); // and setup is not "done"
    },
    SLOW,
  );

  test(
    "a provider the deacon does not know is refused before it can be written",
    () => {
      const home = freshHome();
      runSetup(home, ["--provider", "ollama", "--model", "llama3.2"]);
      // Straight past the CLI's own list, the way a stale flag or script would.
      // The schema is the last gate, and it has to hold on its own.
      const r = Bun.spawnSync([deacon ?? "", "config", "set", "model.provider", "notaprovider"], {
        env: { ...process.env, REGENT_HOME: home },
        stdin: new Uint8Array(),
      });
      expect(r.exitCode).toBe(1);
      expect(r.stdout.toString()).toContain("invalid");
      expect(readConfig(home)).toMatchObject({ model: { provider: "ollama" } });
    },
    SLOW,
  );

  // The deacon-seeded-config gate bug (found 2026-07-14) is fixed by the
  // marker-based gate in ../domain/firstRun.ts — unit-tested in firstRun.test.ts.
  test(
    "wizard completion writes the .setup-done marker",
    () => {
      const home = freshHome();
      const { code } = runSetup(home, ["--provider", "ollama", "--model", "llama3.2"]);
      expect(code).toBe(0);
      expect(existsSync(join(home, ".setup-done"))).toBe(true);
    },
    SLOW,
  );
});
