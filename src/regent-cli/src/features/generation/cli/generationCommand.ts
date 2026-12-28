// `regent generation`: who makes pictures, AI video clips and sound, and with
// which model. The same `generation:` as the App's Settings → Image, video, sound,
// written through the deacon's validated `config.set`, so open sessions follow
// at once. Nothing is chosen by default: Regent asks.
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const USAGE = `usage: regent generation [image|video|audio] <provider> <model>
       regent generation image custom <model> <address>
       regent generation image|video|audio off
       regent generation local     which ones run on this computer
  online, each one costs money: openrouter, openai (image), higgsfield (not for audio)
  on your ChatGPT plan:         chatgpt (image, no model to name; needs OpenAI's Codex program)
  on your own computer, free:   comfyui <workflow>, webui <checkpoint> (image), localai <model>
                                add an address if it isn't at its usual one`;

const KEYS: Record<string, string> = {
  openrouter: "OPENROUTER_API_KEY",
  openai: "OPENAI_API_KEY",
  higgsfield: "HIGGSFIELD_API_KEY",
};
const PROVIDERS: Record<string, readonly string[]> = {
  image: ["openrouter", "openai", "chatgpt", "higgsfield", "comfyui", "webui", "localai", "custom"],
  video: ["openrouter", "higgsfield", "comfyui", "localai"],
  audio: ["comfyui", "localai"],
};
/** Runs on the owner's own computer, and what it needs first. */
const OFFLINE: Record<string, (model: string) => string> = {
  comfyui: (name) =>
    `Not saved yet? In ComfyUI choose Export (API), write {{prompt}} where the text goes, and save it as workflows/${name}.json in Regent's folder`,
  webui: () => "start it with --api, or Regent can't reach it",
  localai: (name) => `Not there yet? Install ${name} in LocalAI`,
};

interface Server {
  readonly name: string;
  readonly provider: string;
  readonly base_url: string;
  readonly running: boolean;
  readonly choices: readonly string[];
  readonly start: string;
}

interface Choice {
  readonly provider: string;
  readonly model: string;
  readonly base_url?: string;
}

/** What to save, or null when the words don't add up. */
function choice(kind: string, args: readonly string[]): Choice | null {
  const [provider = "", model = "", address = "", ...extra] = args;
  if (kind in PROVIDERS && provider === "off" && args.length === 1) {
    return { provider: "", model: "" };
  }
  if (kind === "image" && provider === "chatgpt" && args.length === 1) return { provider, model };
  if (!PROVIDERS[kind]?.includes(provider) || model === "" || extra.length > 0) return null;
  if (address === "") return provider === "custom" ? null : { provider, model };
  if (provider !== "custom" && !(provider in OFFLINE)) return null;
  return /^https?:\/\/[^\s/]/.test(address) ? { provider, model, base_url: address } : null;
}

export async function generationCommand(
  client: IRpcClient,
  args: readonly string[],
): Promise<number> {
  const [kind, ...rest] = args;
  if (kind === undefined) return show(client);
  if (kind === "local" && rest.length === 0) return local(client);
  const value = choice(kind, rest);
  if (value === null) {
    printError(USAGE);
    return EXIT.usage;
  }
  const saved = await client.call("config.set", { path: `generation.${kind}`, value }, 30_000);
  if (!saved.ok) {
    printError(saved.error.message);
    return EXIT.failure;
  }
  out(`${kind}: ${style.value(describe(value))}`);
  const key = KEYS[value.provider];
  if (key) {
    const shape = value.provider === "higgsfield" ? " (both halves, as ID:secret)" : "";
    out(style.grey(`it uses ${key}${shape}. Not saved yet? regent keys set ${key} --stdin`));
  }
  if (value.provider === "chatgpt") {
    out(style.grey("no extra cost, it uses some of your plan's Codex limit"));
    out(style.grey("it needs OpenAI's Codex program, signed in with ChatGPT: codex login"));
  }
  const first = OFFLINE[value.provider];
  if (first) out(style.grey(`free, on your own computer. ${first(value.model)}`));
  return EXIT.ok;
}

function describe(choice: Partial<Choice> | undefined): string {
  if (!choice?.provider) return "not chosen, Regent asks";
  if (choice.provider === "chatgpt") return "your ChatGPT plan, through Codex";
  const named = `${choice.provider} · ${choice.model || "no model yet, Regent asks"}`;
  return choice.base_url ? `${named} · ${choice.base_url}` : named;
}

async function local(client: IRpcClient): Promise<number> {
  const found = await client.call<readonly Server[]>("generation.local", {}, 30_000);
  if (!found.ok) {
    printError(found.error.message);
    return EXIT.failure;
  }
  out(style.heading("On your own computer, free"));
  for (const s of found.value) {
    const state = s.running ? `running at ${s.base_url}` : `not running. ${s.start}`;
    out(`  ${style.teal(s.provider.padEnd(8))} ${s.name}: ${state}`);
    if (s.choices.length > 0) out(`           ${style.value(s.choices.join(", "))}`);
  }
  return EXIT.ok;
}

async function show(client: IRpcClient): Promise<number> {
  const now = await client.call<{ generation?: Record<string, Choice> }>("config.get", {}, 30_000);
  if (!now.ok) {
    printError(now.error.message);
    return EXIT.failure;
  }
  out(style.heading("Pictures, AI video and sound"));
  for (const kind of Object.keys(PROVIDERS)) {
    out(`  ${style.teal(kind.padEnd(6))} ${style.value(describe(now.value.generation?.[kind]))}`);
  }
  out(style.grey("\ncomfyui, webui and localai run on your own computer, free. The online ones"));
  out(style.grey("cost money: Regent shows the price and asks first."));
  out(style.grey("change with: regent generation image|video|audio <provider> <model>"));
  return EXIT.ok;
}
