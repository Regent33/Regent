// Provider + API-key diagnostics shared by `regent doctor` and in-chat
// `/doctor`. Reads the same current multi-provider config shape as the deacon,
// while preserving the legacy `model:` fallback for older installations.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { NONE_YET } from "@features/inspect/cli/nothingYet.ts";
import { isLocked, whyLocked } from "@shared/infrastructure/storage/keyLock.ts";
import { DEFAULT_BASE } from "@shared/kernel/providerEndpoints.ts";
import YAML from "yaml";

/** The kind of provider that is the owner's ChatGPT plan: no key, no address. */
const PLAN = "chatgpt";
const LOCAL = new Set(["ollama", "lmstudio", "llamacpp", "vllm", "litellm"]);

export const maskKey = (key: string): string =>
  key.length <= 12 ? "set" : `${key.slice(0, 8)}…${key.slice(-4)}`;

export function readDotEnvValue(home: string, name: string): string | undefined {
  try {
    for (const raw of readFileSync(join(home, ".env"), "utf8").split("\n")) {
      const trimmed = raw.trim();
      if (trimmed.startsWith(`${name}=`)) {
        const value = trimmed
          .slice(name.length + 1)
          .replace(/^"|"$/g, "")
          .trim();
        return value || undefined;
      }
    }
  } catch {
    // no .env
  }
  return undefined;
}

export const readDotEnvKey = (home: string): string | undefined =>
  readDotEnvValue(home, "REGENT_API_KEY");

interface ProviderSpec {
  readonly kind?: string;
  readonly base_url?: string;
  readonly api_key_env?: string;
}

interface PrimaryObject {
  readonly provider?: string;
  readonly model?: string;
  readonly key_slot?: number;
}

export interface ProviderInfo {
  readonly provider: string;
  readonly kind: string;
  readonly model: string;
  readonly endpoint: string;
  readonly keyCandidates: readonly string[];
  readonly needsKey: boolean;
  readonly isLocal: boolean;
  /** Somebody picked it, and its provider is in config.yaml. Otherwise it is
   * only what the engine would start with. */
  readonly picked: boolean;
  /** Why config.yaml can't be read: "line 3: …". */
  readonly broken?: string;
}

interface ConfigDoc {
  readonly model?: { provider?: string; default?: string; base_url?: string };
  readonly agents_defaults?: { primary?: unknown };
  readonly providers?: Record<string, ProviderSpec>;
}

function conventionalKey(kind: string): string {
  if (kind === "github-models") return "GITHUB_TOKEN";
  if (kind === "ollama-cloud") return "OLLAMA_API_KEY";
  return `${kind.replaceAll("-", "_").toUpperCase()}_API_KEY`;
}

function primaryObject(value: unknown): PrimaryObject | undefined {
  if (typeof value === "object" && value !== null) return value as PrimaryObject;
  if (typeof value !== "string") return undefined;
  const [provider, ...model] = value.split("/");
  return provider && model.length > 0 ? { provider, model: model.join("/") } : undefined;
}

export function readProviderInfo(home: string): ProviderInfo {
  let doc: ConfigDoc | null = null;
  let broken: string | undefined;
  try {
    doc = YAML.parse(readFileSync(join(home, "config.yaml"), "utf8")) as ConfigDoc;
  } catch (error) {
    if (error instanceof YAML.YAMLParseError) {
      // The first line says what; the rest is a drawing of the place.
      const what = error.message.split("\n")[0]?.replace(/ at line \d+.*/, "");
      broken = `line ${error.linePos?.[0].line ?? "?"}: ${what}`;
    }
  }

  const primary = primaryObject(doc?.agents_defaults?.primary);
  if (primary?.provider && primary.model) {
    const spec = doc?.providers?.[primary.provider];
    const kind = spec?.kind ?? primary.provider;
    const rawKeyEnv = spec ? (spec.api_key_env?.trim() ?? "") : conventionalKey(kind);
    const keyEnv =
      rawKeyEnv && primary.key_slot && primary.key_slot >= 2
        ? `${rawKeyEnv}_${primary.key_slot}`
        : rawKeyEnv;
    return {
      provider: primary.provider,
      kind,
      model: primary.model,
      endpoint: spec?.base_url || DEFAULT_BASE[kind] || (kind === PLAN ? "your ChatGPT plan" : "?"),
      keyCandidates: keyEnv ? [keyEnv] : [],
      needsKey: keyEnv !== "",
      isLocal: LOCAL.has(kind),
      picked: spec !== undefined,
    };
  }

  const provider = doc?.model?.provider ?? "anthropic";
  const kindKey = conventionalKey(provider);
  const providerSlots = [kindKey, ...Array.from({ length: 7 }, (_, i) => `${kindKey}_${i + 2}`)];
  return {
    provider,
    kind: provider,
    model: doc?.model?.default ?? "-",
    endpoint: doc?.model?.base_url || DEFAULT_BASE[provider] || "?",
    keyCandidates: providerSlots,
    needsKey: !LOCAL.has(provider),
    isLocal: LOCAL.has(provider),
    picked: false,
    ...(broken ? { broken } : {}),
  };
}

export interface ActiveKeyInfo {
  readonly value?: string;
  readonly source?: string;
  readonly shadowed?: string;
  /** Saved and locked under this name: the CLI knows it is there, not what it is. */
  readonly locked?: string;
}

export function activeProviderKey(home: string, info: ProviderInfo): ActiveKeyInfo {
  for (const name of info.keyCandidates) {
    const envKey = process.env[name]?.trim() || undefined;
    const dotenvKey = readDotEnvValue(home, name);
    const locked = dotenvKey !== undefined && isLocked(dotenvKey);
    if (envKey) {
      return {
        value: envKey,
        source: `shell env ${name}`,
        ...(dotenvKey && !locked && dotenvKey !== envKey ? { shadowed: name } : {}),
      };
    }
    if (locked) return { locked: name, source: `.env ${name}` };
    if (dotenvKey) return { value: dotenvKey, source: `.env ${name}` };
  }
  return {};
}

/** Nobody picked a model, and nothing here could answer without one. */
export const nothingPicked = (info: ProviderInfo, key: ActiveKeyInfo): boolean =>
  !info.picked && info.needsKey && !key.value && !key.locked;

/** Why no key is missing. */
export const noKey = (info: ProviderInfo): string =>
  info.kind === PLAN
    ? "not needed, you sign in with ChatGPT"
    : "not required for this local provider";

/** A picked model that can answer: it needs no key, or has one. */
export function canAnswer(home: string): boolean {
  const info = readProviderInfo(home);
  const key = activeProviderKey(home, info);
  return info.picked && (!info.needsKey || Boolean(key.value ?? key.locked));
}

/** Plain-text diagnostics for the in-chat `/doctor` note. */
export function providerKeyDiagnostics(home: string): string {
  const info = readProviderInfo(home);
  const active = activeProviderKey(home, info);
  if (info.broken) return `Diagnostics\n  ${join(home, "config.yaml")}, ${info.broken}`;
  if (nothingPicked(info, active)) return `Diagnostics\n  model      ${NONE_YET}`;
  const lines = [
    "Diagnostics",
    `  provider   ${info.provider} · ${info.model}`,
    `  endpoint   ${info.endpoint}`,
  ];
  if (active.locked) {
    const why = whyLocked(home, active.locked, readDotEnvValue(home, active.locked) ?? "");
    lines.push(`  API key    ${why ? `✗ ${why}` : `set, locked (from ${active.source})`}`);
  } else if (!active.value && info.needsKey) {
    lines.push(`  API key    ✗ none. Set ${info.keyCandidates[0] ?? "the provider key"}`);
  } else if (!active.value) {
    lines.push(`  API key    ${noKey(info)}`);
  } else {
    lines.push(`  API key    ${maskKey(active.value)} (from ${active.source})`);
    if (active.shadowed) {
      lines.push(
        `  ⚠ shell ${active.shadowed} overrides a different value in .env.`,
        `    Unset it (PowerShell: Remove-Item Env:${active.shadowed}) to use the saved key.`,
      );
    }
  }
  lines.push("", "A 401 means the selected provider rejected its configured key or model.");
  return lines.join("\n");
}
