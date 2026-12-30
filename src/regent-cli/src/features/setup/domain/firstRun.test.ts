import { afterEach, describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { markSetupDone, needsOnboarding } from "./firstRun.ts";

const homes: string[] = [];
const freshHome = () => {
  const h = mkdtempSync(join(tmpdir(), "regent-firstrun-"));
  homes.push(h);
  return h;
};
afterEach(() => {
  for (const h of homes.splice(0)) rmSync(h, { recursive: true, force: true });
});

describe("needsOnboarding", () => {
  test("fresh empty home → wizard", () => {
    expect(needsOnboarding(freshHome())).toBe(true);
  });

  test("deacon-seeded config.yaml alone does NOT skip the wizard (the 2026-07-14 bug)", () => {
    const home = freshHome();
    writeFileSync(join(home, "config.yaml"), "_config_version: 1\n");
    expect(needsOnboarding(home)).toBe(true);
  });

  test("completed wizard (marker) → no wizard, even with no .env (ollama path)", () => {
    const home = freshHome();
    markSetupDone(home);
    expect(needsOnboarding(home)).toBe(false);
  });

  test("pre-marker install with credentials (.env) → no wizard", () => {
    const home = freshHome();
    writeFileSync(join(home, ".env"), "REGENT_API_KEY=sk-test\n");
    expect(needsOnboarding(home)).toBe(false);
  });
});

// Set up with commands alone (`model local`, `model set`), `regent` still
// opened this wizard, and Esc ended the program: the chat never came.
describe("a config.yaml that already works", () => {
  const withConfig = (yaml: string) => {
    const home = freshHome();
    writeFileSync(join(home, "config.yaml"), yaml);
    return home;
  };
  const primary = (provider: string) =>
    `agents_defaults:\n  primary:\n    provider: ${provider}\n    model: m1\n`;

  test("a server without a key, with its model picked → no wizard", () => {
    const local = "providers:\n  mine:\n    kind: llamacpp\n    api_key_env: ''\n";
    expect(needsOnboarding(withConfig(local + primary("mine")))).toBe(false);
  });

  test("a picked model that can't answer yet → wizard", () => {
    const keyed = "providers:\n  far:\n    kind: groq\n    api_key_env: NO_SUCH_KEY_HERE\n";
    expect(needsOnboarding(withConfig(keyed + primary("far")))).toBe(true);
    expect(needsOnboarding(withConfig(primary("gone")))).toBe(true);
    expect(needsOnboarding(withConfig("providers: [\n"))).toBe(true);
  });
});
