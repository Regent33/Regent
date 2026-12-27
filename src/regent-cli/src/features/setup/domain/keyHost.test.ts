// A key goes only to the host it was issued for. These walk setup's choices to
// what the engine reads, with an OpenAI key in the shell. That the engine sends
// a provider's key to that provider's host only is its own test (key_isolation).
import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import YAML from "yaml";
import { keyVarFor, selectSetupKey, setupConfigEntries } from "./writeSetup";

const homes: string[] = [];
const VARS = ["OPENAI_API_KEY", "REGENT_API_KEY"];
const prior = VARS.map((name) => process.env[name]);
beforeEach(() => {
  delete process.env.REGENT_API_KEY;
});
afterEach(() => {
  for (const home of homes.splice(0)) rmSync(home, { recursive: true, force: true });
  VARS.forEach((name, i) => {
    const value = prior[i];
    if (value === undefined) delete process.env[name];
    else process.env[name] = value;
  });
});

/** What `regent setup` leaves in config.yaml, as the deacon's dotted writes build it. */
function configure(baseUrl: string): string {
  const home = mkdtempSync(join(tmpdir(), "regent-keyhost-"));
  homes.push(home);
  const doc: Record<string, unknown> = {};
  const entries = setupConfigEntries({
    provider: "openai",
    model: "gpt-5",
    baseUrl,
    constitution: true,
    keyConfigured: true,
  });
  for (const [path, value] of entries) {
    const keys = path.split(".");
    const last = keys.pop() ?? "";
    let node = doc;
    for (const key of keys) {
      node[key] ??= {};
      node = node[key] as Record<string, unknown>;
    }
    if (value !== null) node[last] = value;
  }
  writeFileSync(join(home, "config.yaml"), YAML.stringify(doc));
  return home;
}

interface Provider {
  readonly kind?: string;
  readonly base_url?: string | null;
  readonly api_key_env?: string;
}

/** The provider the main model is on, as the engine reads it. */
function provider(home: string): Provider {
  const config = YAML.parse(readFileSync(join(home, "config.yaml"), "utf8"));
  return config.providers[config.agents_defaults.primary.provider];
}

describe("openai through setup", () => {
  test("an exported OPENAI_API_KEY with a blank base URL goes to api.openai.com", () => {
    process.env.OPENAI_API_KEY = "sk-proj-fake-openai-issued";
    const home = configure("");
    const keyVar = keyVarFor(home, "openai", "", true);
    expect(selectSetupKey("", false, keyVar)).toBe("sk-proj-fake-openai-issued");
    const { kind, base_url, api_key_env } = provider(home);
    expect([kind, base_url ?? null, api_key_env]).toEqual(["openai", null, "OPENAI_API_KEY"]);
  });

  test("with a custom base URL the OpenAI key is not borrowed", () => {
    process.env.OPENAI_API_KEY = "sk-proj-fake-openai-issued";
    const home = configure("https://gw.example/v1");
    const keyVar = keyVarFor(home, "openai", "https://gw.example/v1", true);
    expect(keyVar).toBe("REGENT_API_KEY");
    expect(selectSetupKey("", false, keyVar)).toBe("");
    // And nothing in the written config can reach the OpenAI var for that host.
    expect(provider(home).api_key_env).toBe("REGENT_API_KEY");
  });
});
