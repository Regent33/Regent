import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { DEFAULT_BASE } from "@shared/kernel/providerEndpoints.ts";
import { LOCAL_PROVIDERS, PROVIDER_KEYS, providerKeyVar } from "./providerKeys";

// `ProviderKind` lives in regent-providers, one concern per file.
const KIND_DIR = resolve(
  import.meta.dir,
  "../../../../..",
  "crates/regent-providers/src/provider_kind",
);

/** The text of `fn <name>` in `file` up to the next `fn` or the end of the impl. */
function body(file: string, name: string): string {
  const source = readFileSync(resolve(KIND_DIR, file), "utf8");
  const start = source.indexOf(`fn ${name}(`);
  // A moved or renamed fn must fail loudly, not parse the whole file.
  if (start < 0) throw new Error(`fn ${name}( not found in ${file}: did ProviderKind move again?`);
  const rest = source.slice(start + 1);
  const end = rest.search(/\n {4}(?:#\[must_use\]|pub fn|fn |\/\/\/)/);
  return end < 0 ? rest : rest.slice(0, end);
}

/** `Self::A | Self::B => "x"` arms as variant → literal. */
function arms(text: string): Map<string, string> {
  const found = new Map<string, string>();
  for (const [, left, value] of text.matchAll(/((?:Self::\w+\s*\|?\s*)+)=>\s*"([^"]+)"/g)) {
    for (const [, variant] of (left ?? "").matchAll(/Self::(\w+)/g)) {
      if (variant !== undefined && value !== undefined) found.set(variant, value);
    }
  }
  return found;
}

describe("provider key table", () => {
  const wire = arms(body("names.rs", "name"));
  // Signed in to (`regent providers login chatgpt`), so setup asks for no key.
  wire.delete("ChatGpt");
  const vars = arms(body("key.rs", "key_env_var"));
  const local = new Set(
    [
      ...(/matches!\(\s*self,([^)]*)\)/.exec(body("mod.rs", "is_local"))?.[1] ?? "").matchAll(
        /Self::(\w+)/g,
      ),
    ].map((m) => m[1]),
  );

  test("every ProviderKind has the same slot here as in the deacon", () => {
    expect(wire.size).toBe(33);
    for (const [variant, name] of wire) {
      expect(PROVIDER_KEYS.get(name), `${name} (${variant})`).toBe(vars.get(variant));
    }
    expect(PROVIDER_KEYS.size).toBe(wire.size);
  });

  test("local providers match the deacon's is_local", () => {
    const names = [...wire].filter(([variant]) => local.has(variant)).map(([, name]) => name);
    expect([...LOCAL_PROVIDERS].sort()).toEqual(names.sort());
  });

  test("a fn that moved fails loudly instead of parsing the whole file", () => {
    expect(() => body("names.rs", "key_env_var")).toThrow("not found in names.rs");
  });
});

describe("providerKeyVar", () => {
  test("a named cloud provider gets its own var", () => {
    expect(providerKeyVar("groq")).toBe("GROQ_API_KEY");
    expect(providerKeyVar("github-models")).toBe("GITHUB_TOKEN");
    expect(providerKeyVar("ollama-cloud")).toBe("OLLAMA_API_KEY");
  });

  test("a custom or unknown OpenAI-compatible endpoint gets the generic slot", () => {
    expect(providerKeyVar("custom")).toBe("REGENT_API_KEY");
    expect(providerKeyVar("my-gateway")).toBe("REGENT_API_KEY");
  });

  test("a local server has no key unless one is being saved", () => {
    expect(providerKeyVar("lmstudio")).toBe("");
    expect(providerKeyVar("lmstudio", true)).toBe("LMSTUDIO_API_KEY");
  });
});

describe("providerKeyVar with a base URL", () => {
  test("the kind's own host, or no base URL, keeps the kind's own var", () => {
    expect(providerKeyVar("openai", true, "")).toBe("OPENAI_API_KEY");
    expect(providerKeyVar("openai", true, "https://api.openai.com/v1")).toBe("OPENAI_API_KEY");
    expect(providerKeyVar("groq", true, "https://API.groq.com/openai/")).toBe("GROQ_API_KEY");
  });

  test("another host gets the generic slot, so the kind's own key never travels there", () => {
    expect(providerKeyVar("openai", true, "https://gw.example/v1")).toBe("REGENT_API_KEY");
    // The deacon's rule is an exact host match: a look-alike is a foreign host.
    expect(providerKeyVar("openai", true, "https://api.openai.com.evil.example")).toBe(
      "REGENT_API_KEY",
    );
    expect(providerKeyVar("openai", true, "not a url")).toBe("REGENT_API_KEY");
  });

  test("a server you run keeps its own optional var wherever it lives", () => {
    expect(providerKeyVar("lmstudio", true, "http://192.168.1.5:1234")).toBe("LMSTUDIO_API_KEY");
    expect(providerKeyVar("lmstudio", false, "http://192.168.1.5:1234")).toBe("");
  });
});

describe("the default hosts setup reasons about", () => {
  const endpoints = readFileSync(resolve(KIND_DIR, "endpoint.rs"), "utf8");
  const wire = arms(body("names.rs", "name"));
  wire.delete("ChatGpt");

  test("DEFAULT_BASE matches openai_base_path for every ProviderKind", () => {
    const bases = new Map<string, string>();
    for (const [, left, url] of endpoints.matchAll(
      /((?:Self::\w+\s*\|?\s*)+)=>\s*\(\s*"([^"]+)"/g,
    )) {
      for (const [, variant] of (left ?? "").matchAll(/Self::(\w+)/g)) {
        if (variant !== undefined && url !== undefined) bases.set(variant, url);
      }
    }
    bases.delete("ChatGpt");
    expect(bases.size).toBe(wire.size);
    for (const [variant, name] of wire) {
      expect(DEFAULT_BASE[name], `${name} (${variant})`).toBe(bases.get(variant));
    }
  });
});
