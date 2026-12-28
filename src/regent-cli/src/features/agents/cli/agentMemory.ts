// `regent agents memory <name> …`: what one agent remembers. Its own notes, from
// its tasks and from you; read before every task, never another agent's.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface Note {
  readonly id: number;
  readonly content: string;
  readonly source: string;
  readonly about: string | null;
  readonly outside: string | null;
  readonly waits: boolean;
}

const USAGE =
  'usage: regent agents memory <name> [add "<note>" | keep <number> | forget <number|all>]';

/** Where a note came from, in a few words. */
export function origin(note: Note): string {
  if (note.outside) return `from ${note.outside}`;
  if (note.source === "owner") return "from you";
  if (note.source === "sent_back") return `you said it when "${note.about ?? "a task"}" came back`;
  return note.about ? `learned in "${note.about}"` : "learned in a task";
}

export function memoryLines(name: string, notes: readonly Note[], used: number, limit: number) {
  if (notes.length === 0)
    return [
      style.grey(`${name} remembers nothing yet: it takes notes in its tasks, or you add one`),
    ];
  const line = (note: Note) =>
    `  ${style.teal(String(note.id).padStart(3))}  ${note.content} ${style.grey(`(${origin(note)})`)}`;
  const waiting = notes.filter((note) => note.waits);
  const kept = notes.filter((note) => !note.waits);
  const lines = [style.heading(`What ${name} remembers`)];
  lines.push(...(kept.length > 0 ? kept.map(line) : [style.grey("  nothing yet")]));
  if (waiting.length > 0) {
    lines.push("", style.heading("Wants to remember, and waits for your yes"));
    lines.push(...waiting.map(line));
    lines.push(style.grey(`yes: regent agents memory ${name} keep <number>`));
  }
  lines.push(style.grey(`${used} of ${limit} characters used`));
  return lines;
}

async function show(client: IRpcClient, name: string): Promise<number> {
  const agent = await client.call<unknown>("agents.show", { name }, 15_000);
  const res = await client.call<{ notes: Note[]; used: number; limit: number }>(
    "agents.notes",
    { name },
    15_000,
  );
  const failed = !agent.ok ? agent : !res.ok ? res : undefined;
  if (failed || !res.ok) {
    printError(failed?.error.message ?? "failed");
    return 1;
  }
  for (const line of memoryLines(name, res.value.notes, res.value.used, res.value.limit)) out(line);
  return 0;
}

export async function agentMemoryCommand(client: IRpcClient, args: string[]): Promise<number> {
  const [name, verb, ...rest] = args;
  const what = rest.join(" ").trim();
  if (!name || (verb && !what)) {
    printError(USAGE);
    return 1;
  }
  if (!verb) return show(client, name);
  const id = /^\d+$/.test(what) ? Number(what) : undefined;
  const asked =
    verb === "add"
      ? { method: "agents.remember", params: { name, note: what }, done: "noted" }
      : verb === "keep" && id !== undefined
        ? { method: "agents.keep_note", params: { name, id }, done: "kept" }
        : verb === "forget" && (id !== undefined || what === "all")
          ? {
              method: "agents.forget_note",
              params: what === "all" ? { name, all: true } : { name, id },
              done: "forgotten",
            }
          : undefined;
  if (!asked) {
    printError(USAGE);
    return 1;
  }
  const res = await client.call<{ ok?: boolean; count?: number }>(
    asked.method,
    asked.params,
    15_000,
  );
  if (!res.ok || res.value.ok === false) {
    printError(res.ok ? `${name} has no such note: ${what}` : res.error.message);
    return 1;
  }
  const count = res.value.count;
  out(`${style.pass("✓")} ${asked.done}${count === undefined ? "" : ` (${count} notes)`}`);
  return 0;
}
