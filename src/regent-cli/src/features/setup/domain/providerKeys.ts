// Which env var holds each provider's key. A key goes only to the host it was
// issued for, so setup writes the chosen provider's OWN var and binds that
// provider to it; it never shares one slot between providers. Mirrors
// `ProviderKind::key_env_var` in the deacon (providerKeys.test.ts pins the two
// together, so a new provider cannot reach setup without its slot).
import { MAX_KEY_SLOTS } from "@shared/kernel/keySlots.ts";
import { DEFAULT_BASE } from "@shared/kernel/providerEndpoints.ts";

/** The generic slot: only for a custom OpenAI-compatible endpoint. */
export const GENERIC_KEY_VAR = "REGENT_API_KEY";

const PROVIDER_KEY_VARS: Readonly<Record<string, string>> = {
  anthropic: "ANTHROPIC_API_KEY",
  openai: "OPENAI_API_KEY",
  openrouter: "OPENROUTER_API_KEY",
  groq: "GROQ_API_KEY",
  deepseek: "DEEPSEEK_API_KEY",
  together: "TOGETHER_API_KEY",
  mistral: "MISTRAL_API_KEY",
  xai: "XAI_API_KEY",
  gemini: "GEMINI_API_KEY",
  moonshot: "MOONSHOT_API_KEY",
  zhipu: "ZHIPU_API_KEY",
  dashscope: "DASHSCOPE_API_KEY",
  fireworks: "FIREWORKS_API_KEY",
  cerebras: "CEREBRAS_API_KEY",
  perplexity: "PERPLEXITY_API_KEY",
  minimax: "MINIMAX_API_KEY",
  nvidia: "NVIDIA_API_KEY",
  sambanova: "SAMBANOVA_API_KEY",
  hyperbolic: "HYPERBOLIC_API_KEY",
  novita: "NOVITA_API_KEY",
  deepinfra: "DEEPINFRA_API_KEY",
  siliconflow: "SILICONFLOW_API_KEY",
  nebius: "NEBIUS_API_KEY",
  chutes: "CHUTES_API_KEY",
  venice: "VENICE_API_KEY",
  cohere: "COHERE_API_KEY",
  "github-models": "GITHUB_TOKEN",
  "ollama-cloud": "OLLAMA_API_KEY",
  "opencode-go": "OPENCODE_API_KEY",
  "alibaba-plan": "ALIBABA_TOKEN_PLAN_API_KEY",
  "mimo-plan": "XIAOMI_API_KEY",
  "stepfun-plan": "STEPFUN_API_KEY",
  // Servers you run: keyless by default, the var is for one put behind a key.
  ollama: "OLLAMA_API_KEY",
  lmstudio: "LMSTUDIO_API_KEY",
  llamacpp: "LLAMACPP_API_KEY",
  vllm: "VLLM_API_KEY",
  litellm: "LITELLM_API_KEY",
};

export const LOCAL_PROVIDERS: ReadonlySet<string> = new Set([
  "ollama",
  "lmstudio",
  "llamacpp",
  "vllm",
  "litellm",
]);

/** Every provider with its own slot, with its var (the parity test reads this). */
export const PROVIDER_KEYS: ReadonlyMap<string, string> = new Map(
  Object.entries(PROVIDER_KEY_VARS),
);

/** Same rule as the deacon's `key_var_for_host`: the host must match exactly. */
function hostOf(url: string): string | undefined {
  try {
    return new URL(url).hostname.replace(/\.$/, "");
  } catch {
    return undefined;
  }
}

/** Whether `baseUrl` is blank or on the host `provider` talks to by default. */
function onDefaultHost(provider: string, baseUrl: string): boolean {
  if (baseUrl.trim() === "") return true;
  const host = hostOf(baseUrl.trim());
  return host !== undefined && host === hostOf(DEFAULT_BASE[provider] ?? "");
}

/**
 * The var setup writes `provider`'s key to. A custom or unknown OpenAI-compatible
 * endpoint gets the generic slot, and so does a named cloud provider pointed at a
 * host that is not its own (`baseUrl`): its own var holds a key issued for its
 * own host. A local server needs no key (`""`) unless one is being saved
 * (`hasKey`), when it gets its own optional var wherever it runs.
 */
export function providerKeyVar(provider: string, hasKey = false, baseUrl = ""): string {
  const own = PROVIDER_KEY_VARS[provider];
  if (own === undefined) return GENERIC_KEY_VAR;
  if (LOCAL_PROVIDERS.has(provider)) return hasKey ? own : "";
  return onDefaultHost(provider, baseUrl) ? own : GENERIC_KEY_VAR;
}

/** Whether `name` is `provider`'s own var: the base var or a canonical `_2`..`_8` slot of it. */
export function isOwnKeyVar(provider: string, name: string): boolean {
  const own = PROVIDER_KEY_VARS[provider];
  if (own === undefined) return false;
  if (name === own) return true;
  const slot = /^(.*)_([2-9])$/.exec(name);
  return slot?.[1] === own && Number(slot[2]) <= MAX_KEY_SLOTS;
}
