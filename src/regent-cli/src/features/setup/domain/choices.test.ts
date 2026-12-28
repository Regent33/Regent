import { describe, expect, test } from "bun:test";
import { oddKey, PLAN, type ProviderInfo } from "./catalog.ts";
import { modelChoices, providerChoices } from "./choices.ts";

const p = (name: string, needs_key = true): ProviderInfo => ({
  name,
  needs_key,
  key_env: "K",
  host: `https://${name}.test`,
  models: [],
});
const CATALOG = [
  p("anthropic"),
  p("openai"),
  p("openrouter"),
  p("groq"),
  p("ollama-cloud"),
  p("lmstudio", false),
  p("ollama", false),
];
const names = (typed: string) => providerChoices(CATALOG, typed).map((c) => c.label);

describe("providers", () => {
  test("the first ones are the ones a new person can use, and the free one is among them", () => {
    expect(names("").slice(0, 3)).toEqual(["openrouter", "ollama", "anthropic"]);
    expect(names("")).toHaveLength(CATALOG.length);
    expect(providerChoices(CATALOG, "")[1]?.hint).toContain("no key");
  });

  test("typing a whole name picks it, as the README says: ollama isn't ollama-cloud", () => {
    expect(names("ollama")).toEqual(["ollama", "ollama-cloud"]);
    expect(names("Open")[0]).toBe("openai");
  });

  test("any other one shows its address, and whether it needs a key", () => {
    const hint = (name: string) => providerChoices(CATALOG, name)[0]?.hint;
    expect(hint("groq")).toBe("https://groq.test");
    expect(hint("lmstudio")).toBe("https://lmstudio.test, no key needed");
  });
});

test("the ChatGPT plan is among the first, and found by its name", () => {
  const all = [...CATALOG, PLAN];
  expect(providerChoices(all, "")[1]?.label).toBe("chatgpt");
  expect(providerChoices(all, "chat")[0]?.hint).toContain("no API key");
});

test("a word that is no key is named, once the provider's keys are known", () => {
  const openrouter = { ...p("openrouter"), key_shape: "sk-or-…" };
  expect(oddKey(openrouter, "hello")).toContain("sk-or-");
  expect(oddKey(openrouter, " sk-or-v1-abc ")).toBeUndefined();
  expect(oddKey(openrouter, "")).toBeUndefined();
  expect(oddKey(p("groq"), "hello")).toBeUndefined();
});

test("Enter takes the recommended model, not the dearest", () => {
  const models = ["claude-fable-5-2", "claude-opus-5-5", "claude-sonnet-5-5"];
  expect(modelChoices("anthropic", models, "")[0]).toEqual({
    label: "claude-sonnet-5-5",
    hint: "recommended",
  });
  expect(modelChoices("anthropic", models, "opus").map((c) => c.label)).toEqual([
    "claude-opus-5-5",
  ]);
  expect(modelChoices("groq", ["b", "a"], "").map((c) => c.label)).toEqual(["b", "a"]);
});
