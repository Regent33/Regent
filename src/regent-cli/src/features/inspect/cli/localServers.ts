// `regent model local [kind] [base-url]` (also `/model local …` in the chat):
// the servers you run on this PC (local Ollama, llama.cpp, LM Studio, vLLM,
// LiteLLM), probed by the deacon (`providers.local`), whether config holds
// them yet or not. Naming one adds it at its default URL (or moves it to the
// URL given) through the validated config.set, then lists what it reports so
// `regent model set <provider>/<model>` can pick it. No key is involved.
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import type { ModelIo } from "./modelCommand.ts";

export interface LocalRow {
  kind: string;
  label: string;
  name: string;
  provider?: string | null;
  add_as: string;
  base_url: string;
  running: boolean;
  models: string[];
  start: string;
  load?: string | null;
}

const MAX_LISTED = 10;

/** Plain words for one server, the same the App's Settings shows. */
export function statusLine(r: LocalRow): string {
  const added = r.provider ? "" : ` Add it: regent model local ${r.kind}`;
  if (!r.running)
    return `${r.name} isn't running at ${r.base_url}. Start it with \`${r.start}\`.${added}`;
  if (r.models.length === 0) {
    const get = r.load ? `Get one: \`${r.load}\`.` : "Load one, then check again.";
    return `${r.name} is running but has no models yet. ${get}${added}`;
  }
  const n = r.models.length === 1 ? "1 model" : `${r.models.length} models`;
  const shown = r.models.slice(0, 3).join(", ") + (r.models.length > 3 ? ", …" : "");
  return `running · ${n}: ${shown}.${added}`;
}

async function probe(client: IRpcClient, io: ModelIo): Promise<LocalRow[] | undefined> {
  const res = await client.call<LocalRow[]>("providers.local", {}, 30_000);
  if (!res.ok) {
    io.error(res.error.message);
    return undefined;
  }
  return Array.isArray(res.value) ? res.value : [];
}

/** The "servers you run" block, also printed under `regent model list`. */
export function printServers(rows: readonly LocalRow[], io: ModelIo): void {
  if (rows.length === 0) return;
  io.line("Servers you run (no key needed):");
  for (const r of rows) {
    io.line(`  ${r.label.padEnd(22)} ${style.grey(r.base_url.padEnd(24))} ${statusLine(r)}`);
  }
}

/** Under `regent model list`: silent when the deacon is too old to probe. */
export async function listServers(client: IRpcClient, io: ModelIo): Promise<void> {
  const res = await client.call<LocalRow[]>("providers.local", {}, 30_000);
  if (res.ok && Array.isArray(res.value)) printServers(res.value, io);
}

/** "llama.cpp", "LM-Studio" and "llamacpp" all name the same kind. */
const norm = (s: string) => s.toLowerCase().replace(/[^a-z]/g, "");

export async function localCommand(
  client: IRpcClient,
  args: string[],
  io: ModelIo,
): Promise<number> {
  const rows = await probe(client, io);
  if (rows === undefined) return 1;
  const [which, url] = args;
  if (!which) {
    printServers(rows, io);
    return 0;
  }
  const row = rows.find((r) => r.kind === norm(which) || norm(r.name) === norm(which));
  if (!row) {
    io.error(`unknown local server '${which}' (one of: ${rows.map((r) => r.kind).join(", ")})`);
    return 1;
  }
  const base = (url ?? row.base_url).trim();
  if (!/^https?:\/\/[^\s/]+/.test(base)) {
    io.error(`'${base}' is not a base URL (like http://localhost:8080)`);
    return 1;
  }
  if (!row.provider || base !== row.base_url) {
    const write = row.provider
      ? { path: `providers.${row.provider}.base_url`, value: base }
      : { path: `providers.${row.add_as}`, value: { kind: row.kind, base_url: base } };
    const set = await client.call("config.set", write, 30_000);
    if (!set.ok) {
      io.error(set.error.message);
      return 1;
    }
  }
  const after = (await probe(client, io))?.find((r) => r.kind === row.kind);
  if (!after) return 1;
  io.line(`${after.label} at ${after.base_url}: ${statusLine(after)}`);
  if (after.provider && after.models.length > 0) {
    io.line("pick one:");
    for (const m of after.models.slice(0, MAX_LISTED))
      io.line(`  regent model set ${after.provider}/${m}`);
  }
  return 0;
}
