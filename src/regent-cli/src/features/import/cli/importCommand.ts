// `regent import claude-code|codex`: copies old chats from another tool into
// Regent. It shows what is there first and copies nothing without a yes. The
// other tool's files are only read.
import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { engineError, type OwnerIo, ownerIo, terminalText } from "@app/cli/ownerIo.ts";
import {
  byProject,
  type Chat,
  dayStart,
  isFresh,
  isProject,
  type Project,
} from "@features/import/domain/chats.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { type Column, renderTable } from "@shared/ui/table.ts";
import { fmtTime } from "@shared/ui/time.ts";

interface Skipped {
  file: string;
  why: string;
}

interface Copied {
  added: number;
  updated: number;
  already: number;
  continued: number;
  skipped: Skipped[];
}

const TOOLS: Record<string, string> = { "claude-code": "Claude Code", codex: "Codex" };
const FLAGS = {
  list: { type: "boolean" },
  all: { type: "boolean" },
  undo: { type: "boolean" },
  yes: { type: "boolean" },
  project: { type: "string" },
  since: { type: "string" },
  chat: { type: "string" },
} as const;
const USAGE =
  "Use regent import claude-code or codex, with --list, --all, --project <name>, --since <2026-12-01>, --chat <id> or --undo.";
// Thousands of chats are read from disk; the engine answers when it is done.
const WAIT_MS = 60 * 60_000;
const SHOWN = 10;

const many = (n: number): string => (n === 1 ? "1 chat" : `${n.toLocaleString("en-US")} chats`);

export async function importCommand(
  profile: string,
  args: readonly string[],
  io: OwnerIo = ownerIo,
): Promise<number> {
  const { values, positionals } = parseFlags(args, FLAGS);
  const [tool = ""] = positionals;
  const label = TOOLS[tool];
  const { project, since, chat } = values as Record<string, string | undefined>;
  const from = since === undefined ? 0 : dayStart(since);
  const picks = [project, since, chat].filter((v) => v !== undefined);
  const wrong =
    label === undefined ||
    positionals.length > 1 ||
    unknownFlags(args, FLAGS).length > 0 ||
    from === null ||
    picks.includes("") ||
    (values.undo === true && (picks.length > 0 || values.all === true || values.list === true)) ||
    (values.all === true && picks.length > 0);
  if (wrong) {
    io.error(USAGE);
    return EXIT.usage;
  }
  const yes = values.yes === true;
  return io.withClient(profile, async (client) => {
    if (values.undo === true) return undo(client, tool, label, yes, io);
    const found = await client.call<{ chats: Chat[]; skipped: Skipped[] }>(
      "import.list",
      { tool },
      WAIT_MS,
    );
    if (!found.ok) {
      io.error(engineError(found.error));
      return EXIT.failure;
    }
    const chats = found.value.chats.filter(
      (c) =>
        c.used_at >= from &&
        (project === undefined || isProject(c, project)) &&
        (chat === undefined || c.id === chat),
    );
    if (chats.length === 0) {
      io.line(`No ${label} chats found${picks.length > 0 ? " that fit" : " on this computer"}.`);
      return EXIT.ok;
    }
    const pick = values.all === true || picks.length > 0;
    if (values.list === true || !pick) {
      show(chats, tool, values.list === true, io);
      skipped(found.value.skipped, io);
      return EXIT.ok;
    }
    const ids = chats.filter(isFresh).map((c) => c.id);
    if (ids.length === 0) {
      io.line(`Nothing new: ${many(chats.length)} already in Regent.`);
      return EXIT.ok;
    }
    if (!yes && !(await io.ask(`Copy ${many(ids.length)} from ${label} into Regent?`))) {
      io.error("Nothing was copied. Answer y in a terminal, or add --yes.");
      return EXIT.failure;
    }
    if (values.all === true) skipped(found.value.skipped, io);
    return copy(client, tool, ids, io);
  });
}

async function copy(client: IRpcClient, tool: string, ids: string[], io: OwnerIo): Promise<number> {
  const live = process.stderr.isTTY === true;
  const stop = client.onNotification((n) => {
    if (!live || n.method !== "import.progress") return;
    const { done, total } = n.params as { done: number; total: number };
    process.stderr.write(done < total ? `\r${done} of ${total}` : "\r\u001b[K");
  });
  const done = await client.call<Copied>("import.start", { tool, ids }, WAIT_MS);
  stop();
  if (!done.ok) {
    io.error(engineError(done.error));
    return EXIT.failure;
  }
  const { added, updated, continued } = done.value;
  const said = [`Copied ${many(added)}.`];
  if (updated > 0) said.push(`${many(updated)} had grown and got the new part.`);
  if (continued > 0) said.push(`${many(continued)} you went on with in Regent stayed as they are.`);
  io.line(said.join(" "));
  skipped(done.value.skipped, io);
  io.line(`See them with regent sessions list. Take this back with regent import ${tool} --undo.`);
  return EXIT.ok;
}

async function undo(
  client: IRpcClient,
  tool: string,
  label: string,
  yes: boolean,
  io: OwnerIo,
): Promise<number> {
  const question = `Remove the newest import from ${label}? Chats you went on with in Regent stay.`;
  if (!yes && !(await io.ask(question))) {
    io.error("Nothing was removed. Answer y in a terminal, or add --yes.");
    return EXIT.failure;
  }
  const done = await client.call<{ removed: number; kept: number }>(
    "import.undo",
    { tool },
    WAIT_MS,
  );
  if (!done.ok) {
    io.error(engineError(done.error));
    return EXIT.failure;
  }
  const { removed, kept } = done.value;
  if (removed + kept === 0) io.line(`There is no import from ${label} to take back.`);
  else {
    const stayed = kept > 0 ? ` ${many(kept)} you went on with stayed.` : "";
    io.line(`Removed ${many(removed)}.${stayed} The files of ${label} were never touched.`);
  }
  return EXIT.ok;
}

function show(chats: readonly Chat[], tool: string, each: boolean, io: OwnerIo): void {
  const fresh = chats.filter(isFresh).length;
  io.line(`${TOOLS[tool]}: ${many(chats.length)}, ${fresh} not in Regent yet.`);
  const project: Column<Project>[] = [
    { header: "PROJECT", get: (p) => terminalText(p.name), flex: true },
    { header: "CHATS", get: (p) => String(p.chats), align: "right" },
    { header: "NEW", get: (p) => String(p.fresh), align: "right" },
    { header: "LAST USED", get: (p) => fmtTime(p.last) },
  ];
  const single: Column<Chat>[] = [
    { header: "CHAT", get: (c) => terminalText(c.id) },
    { header: "TITLE", get: (c) => terminalText(c.title), flex: true },
    { header: "STATE", get: (c) => c.state },
    { header: "LAST USED", get: (c) => fmtTime(c.used_at) },
  ];
  const lines = each ? renderTable(chats, single) : renderTable(byProject(chats), project);
  for (const line of lines) io.line(line);
  io.line(
    `Copy them with regent import ${tool} --all, --project <name>, --since <date> or --chat <id>.`,
  );
}

function skipped(files: readonly Skipped[], io: OwnerIo): void {
  for (const { file, why } of files.slice(0, SHOWN)) {
    io.line(`Left out ${terminalText(file)}: ${terminalText(why)}`);
  }
  if (files.length > SHOWN) io.line(`and ${files.length - SHOWN} more files left out`);
}
