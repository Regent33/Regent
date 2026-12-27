// What the setup's lists show, and in which order: for somebody who has never
// heard of any of these names, and presses Enter.
import type { ProviderInfo } from "./catalog.ts";

export interface Choice {
  readonly label: string;
  readonly hint: string;
}

/** The first ones to see, each with what it means for you. */
const FIRST: Readonly<Record<string, string>> = {
  openrouter: "one key for the models of every company",
  chatgpt: "your ChatGPT plan: you sign in, no API key",
  ollama: "runs on this computer: free, private, no key",
  anthropic: "Claude",
  openai: "GPT",
  gemini: "Google Gemini",
};

/** The model to begin with. Elsewhere it's the first of the list. */
export const RECOMMENDED: Readonly<Record<string, string>> = {
  anthropic: "claude-sonnet-5-5",
  ollama: "llama3.2",
  "ollama-cloud": "glm-5.4",
};

/** What was typed comes first: "ollama" picked "ollama-cloud", which needs a key. */
function closeness(name: string, typed: string): number {
  if (name === typed) return 0;
  return name.startsWith(typed) ? 1 : 2;
}

export function providerChoices(
  catalog: readonly ProviderInfo[],
  typed: string,
): (Choice & { readonly provider: ProviderInfo })[] {
  const want = typed.trim().toLowerCase();
  const names = Object.keys(FIRST);
  const place = (p: ProviderInfo) =>
    names.includes(p.name) ? names.indexOf(p.name) : names.length;
  return catalog
    .filter((p) => p.name.includes(want))
    .sort((a, b) =>
      want === "" ? place(a) - place(b) : closeness(a.name, want) - closeness(b.name, want),
    )
    .map((provider) => ({
      label: provider.name,
      hint:
        FIRST[provider.name] ??
        (provider.needs_key ? provider.host : `${provider.host}, no key needed`),
      provider,
    }));
}

export function modelChoices(provider: string, models: readonly string[], typed: string): Choice[] {
  const want = typed.trim().toLowerCase();
  const best = RECOMMENDED[provider];
  return models
    .filter((m) => m.toLowerCase().includes(want))
    .sort((a, b) => Number(b === best) - Number(a === best))
    .map((m) => ({ label: m, hint: m === best ? "recommended" : "" }));
}
