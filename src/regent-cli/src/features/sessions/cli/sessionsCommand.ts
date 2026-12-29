// `regent sessions [list] [--limit N] [--all]` and `regent sessions search <words>`.
import { parseFlags, unknownFlags } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import { listChats, nameOf, shortIds, withWords } from "@features/sessions/data/chats.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { type Column, renderTable } from "@shared/ui/table.ts";
import { fmtTime } from "@shared/ui/time.ts";

const SPEC = {
  limit: { type: "string" },
  all: { type: "boolean" },
  json: { type: "boolean" },
} as const;

export async function sessionsCommand(client: IRpcClient, args: string[]): Promise<number> {
  const { values, positionals } = parseFlags(args, SPEC);
  const limit = values.limit === undefined ? 20 : Number(values.limit);
  if (unknownFlags(args, SPEC).length > 0 || !Number.isInteger(limit) || limit < 1) {
    printError("usage: regent sessions list [--limit <number>] [--all] [--json]");
    return EXIT.usage;
  }
  const all = values.all === true;
  const json = values.json === true;
  if (positionals[0] === "search") {
    return search(client, positionals.slice(1).join(" "), limit, all, json);
  }

  const listed = await listChats(client, limit, all);
  if (!listed.ok) {
    printError(listed.error.message);
    return EXIT.failure;
  }
  const chats = await withWords(client, listed.value);
  if (json) return printJson(chats);
  if (chats.length === 0) {
    out(style.grey("no chats yet: `regent` opens one"));
    return EXIT.ok;
  }
  const short = shortIds(chats);
  const columns: Column<(typeof chats)[number]>[] = [
    {
      header: "CHAT",
      get: (c) => short.get(c.session_id) ?? c.session_id,
      paint: (c) => style.teal(c),
    },
    { header: "ABOUT", get: nameOf, flex: true, min: 12 },
    ...(all ? [{ header: "FROM", get: (c: (typeof chats)[number]) => c.source ?? "-" }] : []),
    { header: "MESSAGES", get: (c) => String(c.message_count), align: "right" },
    {
      header: "LAST USED",
      get: (c) => fmtTime(c.last_activity_at ?? c.started_at),
      paint: (c) => style.grey(c),
    },
  ];
  // As many as were asked for: there may be more.
  const newest = chats.length === limit ? "The newest chats" : "Chats";
  out(style.heading(`${newest}: ${chats.length}`));
  for (const line of renderTable(chats, columns)) out(line);
  out(style.grey("open one: regent sessions resume <chat>   the newest: regent --continue"));
  return EXIT.ok;
}

async function search(
  client: IRpcClient,
  query: string,
  limit: number,
  all: boolean,
  json: boolean,
): Promise<number> {
  if (!query) {
    printError("usage: regent sessions search <words>");
    return EXIT.usage;
  }
  const res = await client.call<Array<{ session_id: string; role: string; snippet: string }>>(
    "session.search",
    { query, limit, user_facing: !all },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return EXIT.failure;
  }
  if (json) return printJson(res.value);
  if (res.value.length === 0) out(style.grey("no matches"));
  for (const h of res.value) {
    out(`${style.teal(h.session_id)} ${style.grey(`[${h.role}]`)} ${h.snippet}`);
  }
  return EXIT.ok;
}
