// `regent voice stt` and `regent voice keys`: how the call hears you
// (this computer, or a hosted speech-to-text on your own key),
// and the keys a provider holds, masked, marking the ones in use. The same
// choices as the App's Settings → Voice. The deacon reads the keys, so this
// command never sees one.
import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { type CallVoice, keyInUse, readCallVoice } from "./callVoiceCommand.ts";

/** The listening choice: the voice's shape without a voice. */
export type CallListen = Omit<CallVoice, "voice">;

const LISTENERS = "nvidia|groq|openai|deepgram|elevenlabs|cartesia|fish";
const FLAGS = {
  model: { type: "string" },
  slot: { type: "string" },
  switch: { type: "string" },
} as const;
const USAGE = `usage: regent voice stt [set [<whisper|${LISTENERS}>] [--model <id>] [--slot <1-8>] [--switch on|off]]`;

/** The listening choice as one line. */
export function describeListen(v: CallListen): string {
  const p = v.providers.find((x) => x.id === v.provider);
  if (!p || p.key_var === null) {
    const how =
      v.model === "whisper" ? "Whisper only" : "Parakeet for English, Whisper for the rest";
    return `On this computer · ${how}`;
  }
  const keys = p.keys ?? [];
  const key =
    keys.length > 1
      ? ` · key ${keyInUse(v, keys)}${v.switch === false ? "" : ", switches when it fails"}`
      : "";
  const model = v.model || p.models[0] || "";
  return `${p.label} · ${model}${p.has_key ? key : ` · no key (${p.key_var})`}`;
}

/** `voice keys <provider>`: each saved slot, masked, marking the key the
 * voice and the listening use. */
export function describeKeys(
  id: string,
  voice: CallListen,
  listen?: CallListen,
): string[] | string {
  const p = [...voice.providers, ...(listen?.providers ?? [])].find((x) => x.id === id);
  if (!p || p.key_var === null) return `"${id}" has no keys`;
  const keys = p.keys ?? [];
  if (keys.length === 0) return `no ${p.label} key yet: regent keys set ${p.key_var} --stdin`;
  const usedBy = (c: CallListen | undefined) =>
    c?.provider === id ? keyInUse(c, keys) : undefined;
  const [forVoice, forInput] = [usedBy(voice), usedBy(listen)];
  return keys.map(({ slot, masked }) => {
    const name = slot === 1 ? p.key_var : `${p.key_var}_${slot}`;
    const marks = [slot === forVoice && "voice", slot === forInput && "input"].filter(Boolean);
    const mark = marks.length > 0 ? `  ← ${marks.join(", ")}` : "";
    return `  ${String(slot).padEnd(3)}${(name ?? "").padEnd(24)} ${masked ?? ""}${mark}`;
  });
}

async function readListen(client: IRpcClient): Promise<CallListen | undefined> {
  const res = await client.call<CallListen>("voice.call_listen", {}, 15_000);
  if (res.ok) return res.value;
  printError(res.error.message);
  return undefined;
}

export async function callListenStt(client: IRpcClient, args: readonly string[]): Promise<number> {
  const bad = unknownFlags(args, FLAGS);
  const { values, positionals } = parseFlags(args, FLAGS);
  const [sub, provider, ...extra] = positionals;
  if (bad.length > 0 || extra.length > 0 || (sub !== undefined && sub !== "set")) {
    printError(USAGE);
    return EXIT.usage;
  }
  if (sub === "set") {
    const params: Record<string, string> = {};
    if (provider) params.provider = provider;
    if (typeof values.model === "string") params.model = values.model;
    if (typeof values.slot === "string") params.key = values.slot;
    if (typeof values.switch === "string") params.switch = values.switch;
    if (Object.keys(params).length === 0) {
      printError(USAGE);
      return EXIT.usage;
    }
    const set = await client.call<{ note?: string }>("voice.call_listen_set", params, 15_000);
    if (!set.ok) {
      printError(set.error.message);
      return EXIT.usage;
    }
    if (set.value.note) out(style.grey(set.value.note));
  }
  const listen = await readListen(client);
  if (listen === undefined) return EXIT.failure;
  out(`${style.teal("speech-to-text".padEnd(15))} ${style.value(describeListen(listen))}`);
  if (sub === undefined) {
    out(style.grey(`\nchange with: regent voice stt set <whisper|${LISTENERS}>`));
    out(style.grey("on this computer: regent voice stt set whisper --model <auto|whisper>"));
    out(style.grey("keys:        regent voice keys <provider>"));
  }
  return EXIT.ok;
}

export async function callVoiceKeys(client: IRpcClient, args: readonly string[]): Promise<number> {
  const [id, ...extra] = args;
  if (!id || extra.length > 0) {
    printError("usage: regent voice keys <provider>");
    return EXIT.usage;
  }
  const voice = await readCallVoice(client);
  if (voice === undefined) return EXIT.failure;
  const listen = await readListen(client);
  const lines = describeKeys(id, voice, listen);
  if (typeof lines === "string") {
    printError(lines);
    return EXIT.usage;
  }
  for (const line of lines) out(line);
  const p = [...voice.providers, ...(listen?.providers ?? [])].find((x) => x.id === id);
  const used = new Set((p?.keys ?? []).map((k) => k.slot));
  const next = [1, 2, 3, 4, 5, 6, 7, 8].find((n) => !used.has(n));
  out(style.grey(`\nuse another: regent voice tts|stt set ${id} --slot <n>`));
  if (next !== undefined) {
    const name = next === 1 ? (p?.key_var ?? "") : `${p?.key_var ?? ""}_${next}`;
    out(style.grey(`add one:     regent keys set ${name} --stdin`));
  }
  return EXIT.ok;
}
