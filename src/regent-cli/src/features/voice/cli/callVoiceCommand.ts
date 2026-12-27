// `regent voice tts`, `regent voice voices` and `regent voice keys`: the
// call's voice, Kokoro on this computer or a hosted voice on your own key,
// the same choice as the App's Settings → Voice → Call voice. Keys go in with
// `regent keys set FISH_API_KEY --stdin` (more with `FISH_API_KEY_2` …); the
// deacon reads them and fetches voice lists, so this command never sees a key.
import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export interface KeySlot {
  readonly slot: number;
  readonly masked?: string;
}

export interface Provider {
  readonly id: string;
  readonly label: string;
  readonly models: readonly string[];
  readonly key_var: string | null;
  readonly has_key: boolean;
  readonly keys?: readonly KeySlot[];
  /** The day its maker switches it off (`2027-01-06`). */
  readonly ends?: string | null;
}

export interface CallVoice {
  readonly provider: string;
  readonly voice: string;
  readonly model: string;
  readonly key?: number;
  readonly switch?: boolean;
  readonly providers: readonly Provider[];
}

export const HOSTED = "elevenlabs|cartesia|fish|deepgram|openai|nvidia";
const FLAGS = {
  voice: { type: "string" },
  model: { type: "string" },
  slot: { type: "string" },
  switch: { type: "string" },
} as const;
const USAGE = `usage: regent voice tts [set [<kokoro|${HOSTED}>] [--voice <id>] [--model <id>] [--slot <1-8>] [--switch on|off]]`;

/** The key the call speaks with: the chosen slot, or the first filled one
 * when the chosen one is empty (as the voice server does). */
export function keyInUse(v: { key?: number }, keys: readonly KeySlot[]): number | undefined {
  const chosen = v.key ?? 1;
  return keys.some((k) => k.slot === chosen) ? chosen : keys[0]?.slot;
}

/** The call voice as one line: provider, then voice, model and key when hosted. */
export function describeCallVoice(v: CallVoice): string {
  const p = v.providers.find((x) => x.id === v.provider);
  if (!p || p.key_var === null) return "Kokoro (on this computer)";
  const model = v.model || p.models[0] || "";
  const voice = v.voice || "no voice picked yet";
  const keys = p.keys ?? [];
  const key =
    keys.length > 1
      ? ` · key ${keyInUse(v, keys)}${v.switch === false ? "" : ", switches when it fails"}`
      : "";
  const ends = p.ends ? ` · ${p.label} switches it off on ${p.ends}` : "";
  return `${p.label} · ${voice} · ${model}${p.has_key ? key : ` · no key (${p.key_var})`}${ends}`;
}

export async function readCallVoice(client: IRpcClient): Promise<CallVoice | undefined> {
  const res = await client.call<CallVoice>("voice.call_voice", {}, 15_000);
  if (res.ok) return res.value;
  printError(res.error.message);
  return undefined;
}

export async function callVoiceTts(client: IRpcClient, args: readonly string[]): Promise<number> {
  const bad = unknownFlags(args, FLAGS);
  const { values, positionals } = parseFlags(args, FLAGS);
  const [sub, provider, ...extra] = positionals;
  if (bad.length > 0 || extra.length > 0 || (sub !== undefined && sub !== "set")) {
    printError(USAGE);
    return EXIT.usage;
  }
  if (sub === "set") {
    const params: Record<string, string | number | boolean> = {};
    if (provider) params.provider = provider;
    for (const key of ["voice", "model"] as const) {
      if (typeof values[key] === "string") params[key] = values[key];
    }
    if (typeof values.slot === "string") params.key = values.slot;
    if (typeof values.switch === "string") params.switch = values.switch;
    if (Object.keys(params).length === 0) {
      printError(USAGE);
      return EXIT.usage;
    }
    const set = await client.call<{ note?: string }>("voice.call_voice_set", params, 15_000);
    if (!set.ok) {
      printError(set.error.message);
      return EXIT.usage;
    }
    if (set.value.note) out(style.grey(set.value.note));
  }
  const voice = await readCallVoice(client);
  if (voice === undefined) return EXIT.failure;
  out(`${style.teal("text-to-speech".padEnd(15))} ${style.value(describeCallVoice(voice))}`);
  if (sub === undefined) {
    out(style.grey(`\nchange with: regent voice tts set <kokoro|${HOSTED}> --voice <id>`));
    out(style.grey(`voices:      regent voice voices <${HOSTED}>`));
    out(style.grey("keys:        regent voice keys <provider>"));
  }
  return EXIT.ok;
}

export async function callVoiceVoices(
  client: IRpcClient,
  args: readonly string[],
): Promise<number> {
  const [provider, ...extra] = args;
  if (!provider || extra.length > 0) {
    printError(`usage: regent voice voices <${HOSTED}>`);
    return EXIT.usage;
  }
  const res = await client.call<{ voices: { id: string; name: string; detail: string }[] }>(
    "voice.voices",
    { provider },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return EXIT.failure;
  }
  for (const v of res.value.voices) {
    out(
      `  ${style.value(v.id.padEnd(24))} ${v.name}${v.detail ? style.grey(`  ${v.detail}`) : ""}`,
    );
  }
  out(style.grey(`\npick one: regent voice tts set ${provider} --voice <id>`));
  return EXIT.ok;
}
