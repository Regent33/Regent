import { describe, expect, test } from "bun:test";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { selectSetupKey, setupConfigEntries, writeEnv } from "./writeSetup";

const entry = (entries: readonly (readonly [string, unknown])[], key: string) =>
  entries.find(([k]) => k === key)?.[1];

describe("setup config contract", () => {
  test("does not attach an unrelated generic cloud key to a keyless local provider", () => {
    const env = { REGENT_API_KEY: "generic-cloud-key" };
    expect(selectSetupKey("", true, "", env)).toBe("");
    expect(selectSetupKey("explicit-local-key", true, "", env)).toBe("explicit-local-key");
  });

  test("an environment key is borrowed only from the var setup will bind", () => {
    const env = { REGENT_API_KEY: "generic-cloud-key", GROQ_API_KEY: "groq-own-key" };
    expect(selectSetupKey("", false, "GROQ_API_KEY", env)).toBe("groq-own-key");
    expect(selectSetupKey("", false, "OPENROUTER_API_KEY", env)).toBe("");
    // The generic slot may hold any provider's key: never borrowed silently (OOS-1).
    expect(selectSetupKey("", false, "REGENT_API_KEY", env)).toBe("");
    expect(selectSetupKey("typed", false, "REGENT_API_KEY", env)).toBe("typed");
    expect(selectSetupKey("typed", false, "GROQ_API_KEY", env)).toBe("typed");
  });

  test("setup binds a provider to its own key var", () => {
    const groq = setupConfigEntries({
      provider: "groq",
      model: "llama-3.3-70b",
      baseUrl: "",
      constitution: true,
      keyConfigured: true,
    });
    expect(entry(groq, "providers.groq.api_key_env")).toBe("GROQ_API_KEY");
    const custom = setupConfigEntries({
      provider: "custom",
      model: "m",
      baseUrl: "https://gw.example/v1",
      constitution: true,
      keyConfigured: true,
    });
    expect(entry(custom, "providers.custom.api_key_env")).toBe("REGENT_API_KEY");
  });

  test("a binding the owner set by hand is kept", () => {
    const entries = (keyConfigured: boolean) =>
      setupConfigEntries({
        provider: "groq",
        model: "m",
        baseUrl: "",
        constitution: true,
        keyConfigured,
        existing: { api_key_env: "MY_GROQ_KEY" },
      });
    expect(entry(entries(false), "providers.groq.api_key_env")).toBe("MY_GROQ_KEY");
    expect(entry(entries(true), "providers.groq.api_key_env")).toBe("MY_GROQ_KEY");
  });

  test("a legacy generic binding moves to the provider's own var on its own host (N1)", () => {
    const entries = (keyConfigured: boolean) =>
      setupConfigEntries({
        provider: "groq",
        model: "m",
        baseUrl: "",
        constitution: true,
        keyConfigured,
        existing: { api_key_env: "REGENT_API_KEY" },
      });
    // Typed or not: the generic slot may hold another host's key.
    expect(entry(entries(false), "providers.groq.api_key_env")).toBe("GROQ_API_KEY");
    expect(entry(entries(true), "providers.groq.api_key_env")).toBe("GROQ_API_KEY");
  });

  test("a named provider at another host binds the generic slot, not its own var", () => {
    const entries = (existing?: { api_key_env: string }) =>
      setupConfigEntries({
        provider: "openai",
        model: "m",
        baseUrl: "https://gw.example/v1",
        constitution: true,
        keyConfigured: true,
        ...(existing ? { existing } : {}),
      });
    expect(entry(entries(), "providers.openai.api_key_env")).toBe("REGENT_API_KEY");
    // The real OpenAI key already bound there is the owner's, not the gateway's.
    expect(entry(entries({ api_key_env: "OPENAI_API_KEY" }), "providers.openai.api_key_env")).toBe(
      "REGENT_API_KEY",
    );
    // A var the owner picked by hand stays theirs.
    expect(entry(entries({ api_key_env: "MY_GW_KEY" }), "providers.openai.api_key_env")).toBe(
      "MY_GW_KEY",
    );
  });

  test("registers a keyless local provider and makes it the primary route", () => {
    expect(
      setupConfigEntries({
        provider: "lmstudio",
        model: "local-model",
        baseUrl: "http://localhost:1234",
        constitution: true,
        keyConfigured: false,
      }),
    ).toEqual([
      ["model.provider", "lmstudio"],
      ["model.default", "local-model"],
      ["model.base_url", "http://localhost:1234"],
      ["providers.lmstudio.kind", "lmstudio"],
      ["providers.lmstudio.base_url", "http://localhost:1234"],
      ["providers.lmstudio.api_key_env", ""],
      ["providers.lmstudio.models", ["local-model"]],
      ["agents_defaults.primary", { provider: "lmstudio", model: "local-model" }],
      ["constitution.enabled", true],
    ]);
  });

  test("preserves existing provider models and protected-local key configuration", () => {
    expect(
      setupConfigEntries({
        provider: "lmstudio",
        model: "new-model",
        baseUrl: "http://localhost:1234",
        constitution: true,
        keyConfigured: false,
        existing: { api_key_env: "LMSTUDIO_API_KEY", models: ["old-model"] },
      }),
    ).toContainEqual(["providers.lmstudio.models", ["old-model", "new-model"]]);
    expect(
      setupConfigEntries({
        provider: "lmstudio",
        model: "new-model",
        baseUrl: "http://localhost:1234",
        constitution: true,
        keyConfigured: false,
        existing: { api_key_env: "LMSTUDIO_API_KEY", models: ["old-model"] },
      }),
    ).toContainEqual(["providers.lmstudio.api_key_env", "LMSTUDIO_API_KEY"]);
  });
});

test("an ACL failure leaves the previous secret file untouched", () => {
  const home = mkdtempSync(join(tmpdir(), "regent-setup-acl-"));
  try {
    writeFileSync(join(home, ".env"), "REGENT_API_KEY=old-secret\nOTHER=value\n");
    expect(() =>
      writeEnv(home, "REGENT_API_KEY", "next-value", () => {
        throw new Error("ACL denied");
      }),
    ).toThrow("ACL denied");
    expect(readFileSync(join(home, ".env"), "utf8")).toBe(
      "REGENT_API_KEY=old-secret\nOTHER=value\n",
    );
    expect(
      readdirSync(home).filter((name) => name.includes(".tmp.") || name.endsWith(".lock")),
    ).toEqual([]);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test("setup normalizes duplicate model-key assignments under the shared lock", () => {
  const home = mkdtempSync(join(tmpdir(), "regent-setup-duplicates-"));
  try {
    writeFileSync(
      join(home, ".env"),
      "REGENT_API_KEY=old-one\nOTHER=value\n REGENT_API_KEY=old-two\n",
    );
    writeEnv(home, "REGENT_API_KEY", "canonical");
    const saved = readFileSync(join(home, ".env"), "utf8");
    expect(saved.match(/REGENT_API_KEY=/g)?.length).toBe(1);
    expect(saved).toContain("REGENT_API_KEY=canonical");
    expect(saved).toContain("OTHER=value");
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test("setup cannot inject another environment assignment through its key", () => {
  const home = mkdtempSync(join(tmpdir(), "regent-setup-injection-"));
  try {
    expect(() => writeEnv(home, "GROQ_API_KEY", "safe\nREGENT_AUTO_APPROVE=1")).toThrow(
      "GROQ_API_KEY must be a single line",
    );
    expect(() => writeEnv(home, "GROQ_API_KEY", "safe\0value")).toThrow("NUL");
    expect(readdirSync(home)).toEqual([]);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test("switching providers leaves the first provider's key and binding alone", () => {
  const home = mkdtempSync(join(tmpdir(), "regent-setup-switch-"));
  try {
    writeEnv(home, "GROQ_API_KEY", "groq-value");
    writeEnv(home, "OPENROUTER_API_KEY", "openrouter-value");
    const saved = readFileSync(join(home, ".env"), "utf8");
    expect(saved).toContain("GROQ_API_KEY=groq-value");
    expect(saved).toContain("OPENROUTER_API_KEY=openrouter-value");
    expect(saved).not.toContain("REGENT_API_KEY");
    const second = setupConfigEntries({
      provider: "openrouter",
      model: "m",
      baseUrl: "",
      constitution: true,
      keyConfigured: true,
    });
    expect(second.map(([k]) => k).filter((k) => k.startsWith("providers.groq"))).toEqual([]);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
