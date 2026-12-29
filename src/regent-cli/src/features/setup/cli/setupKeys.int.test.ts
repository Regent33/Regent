// Where `regent setup` puts a key (compiled CLI, sandboxed home; harness: setupHarness.ts).
import { afterEach, describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { freshHome, full, readConfig, removeHomes, runSetup, SLOW } from "./setupHarness.ts";

afterEach(removeHomes);

const gwArgs = [
  ...["--provider", "openai", "--model", "gpt-5"],
  ...["--base-url", "https://gw.example/v1"],
];

describe.skipIf(!full)("setup keys (compiled CLI, sandboxed home)", () => {
  test(
    "--key-stdin lands in the provider's own var, bound in config.yaml, never as a value there",
    () => {
      const home = freshHome();
      const { code } = runSetup(
        home,
        [...["--provider", "anthropic"], ...["--model", "claude-sonnet-4-6"], "--key-stdin"],
        "sk-ant-test-not-a-real-key\n",
      );
      expect(code).toBe(0);
      const saved = readFileSync(join(home, ".env"), "utf8");
      expect(saved).toContain("ANTHROPIC_API_KEY=sk-ant-test-not-a-real-key");
      expect(saved).not.toContain("REGENT_API_KEY");
      expect(readFileSync(join(home, "config.yaml"), "utf8")).not.toContain("sk-ant-");
      expect(readConfig(home)).toMatchObject({
        providers: { anthropic: { api_key_env: "ANTHROPIC_API_KEY" } },
      });
    },
    SLOW,
  );

  test(
    "setting up a second provider leaves the first one's key and binding alone",
    () => {
      const home = freshHome();
      const groq = ["--provider", "groq", "--model", "llama-3.3-70b", "--key-stdin"];
      runSetup(home, groq, "groq-test-value\n");
      const router = ["--provider", "openrouter", "--model", "openai/gpt-4o", "--key-stdin"];
      const { code } = runSetup(home, router, "openrouter-test-value\n");
      expect(code).toBe(0);
      const saved = readFileSync(join(home, ".env"), "utf8");
      expect(saved).toContain("GROQ_API_KEY=groq-test-value");
      expect(saved).toContain("OPENROUTER_API_KEY=openrouter-test-value");
      expect(readConfig(home)).toMatchObject({
        providers: {
          groq: { api_key_env: "GROQ_API_KEY" },
          openrouter: { api_key_env: "OPENROUTER_API_KEY" },
        },
      });
    },
    SLOW,
  );

  test(
    "a named provider at another host takes the generic slot and never borrows its own var",
    () => {
      const home = freshHome();
      const args = [
        "--provider",
        "openai",
        "--model",
        "gpt-5",
        "--base-url",
        "https://gw.example/v1",
      ];
      const { code } = runSetup(home, [...args, "--key-stdin"], "gw-test-value\n", {
        OPENAI_API_KEY: "sk-real-openai-not-for-gw",
      });
      expect(code).toBe(0);
      const saved = readFileSync(join(home, ".env"), "utf8");
      expect(saved).toContain("REGENT_API_KEY=gw-test-value");
      expect(saved).not.toContain("sk-real-openai");
      expect(readConfig(home)).toMatchObject({
        providers: { openai: { api_key_env: "REGENT_API_KEY", base_url: "https://gw.example/v1" } },
      });
    },
    SLOW,
  );

  test(
    "an exported OPENAI_API_KEY is borrowed for api.openai.com and bound to its own var",
    () => {
      const home = freshHome();
      const { code } = runSetup(home, ["--provider", "openai", "--model", "gpt-5"], "", {
        OPENAI_API_KEY: "sk-real-openai-for-openai",
      });
      expect(code).toBe(0);
      expect(readFileSync(join(home, ".env"), "utf8")).toContain(
        "OPENAI_API_KEY=sk-real-openai-for-openai",
      );
      expect(readConfig(home)).toMatchObject({
        providers: { openai: { api_key_env: "OPENAI_API_KEY" } },
      });
    },
    SLOW,
  );

  test(
    "pointing a gateway setup back at the provider's own host rebinds its own var (N1)",
    () => {
      const home = freshHome();
      const gw = [
        "--provider",
        "openai",
        "--model",
        "gpt-5",
        "--base-url",
        "https://gw.example/v1",
      ];
      runSetup(home, [...gw, "--key-stdin"], "gw-test-value\n");
      const { code, out } = runSetup(home, ["--provider", "openai", "--model", "gpt-5"]);
      expect(code).toBe(0);
      expect(readConfig(home)).toMatchObject({
        providers: { openai: { api_key_env: "OPENAI_API_KEY" } },
      });
      expect(out).toContain("regent keys set OPENAI_API_KEY");
      expect(out).not.toContain("REGENT_API_KEY");
    },
    SLOW,
  );

  test(
    "a shell REGENT_API_KEY on a custom host, with no key given: refused, nothing written (B1)",
    () => {
      const home = freshHome();
      const { code, out } = runSetup(home, gwArgs, "", { REGENT_API_KEY: "shell-key-not-for-gw" });
      expect(code).toBe(1);
      expect(out).toContain("overrides");
      expect(out).toContain("Remove-Item Env:REGENT_API_KEY");
      expect(out).toContain("unset REGENT_API_KEY");
      expect(out).not.toContain("--key-stdin\n");
      expect(existsSync(join(home, "config.yaml"))).toBe(false);
      expect(existsSync(join(home, ".env"))).toBe(false);
    },
    SLOW,
  );

  test(
    "a --key-stdin key that differs from the shell REGENT_API_KEY is refused (B1)",
    () => {
      const home = freshHome();
      const run = runSetup(home, [...gwArgs, "--key-stdin"], "typed-gw-key\n", {
        REGENT_API_KEY: "shell-key-not-for-gw",
      });
      expect(run.code).toBe(1);
      expect(existsSync(join(home, "config.yaml"))).toBe(false);
      expect(existsSync(join(home, ".env"))).toBe(false);
    },
    SLOW,
  );

  test(
    "a --key-stdin key equal to the shell REGENT_API_KEY goes through, bound to it (B1)",
    () => {
      const home = freshHome();
      const run = runSetup(home, [...gwArgs, "--key-stdin"], "same-key\n", {
        REGENT_API_KEY: "same-key",
      });
      expect(run.code).toBe(0);
      expect(readConfig(home)).toMatchObject({
        providers: { openai: { api_key_env: "REGENT_API_KEY" } },
      });
    },
    SLOW,
  );
});
