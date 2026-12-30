// `regent keys move [<FROM> <TO>]` — the Desktop's Settings → API keys → Move,
// for an owner without the app (B2). Bare, it lists the deacon's pending moves
// (`keys.migrations`); with a pair, it runs one (`keys.move`), which only
// accepts a listed pair. Both RPCs speak var names only, never values, and
// nothing here prompts.
import { EXIT } from "@app/cli/exit.ts";
import { out, printError, withClient } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { type KeyMigration, parseKeyMigrations } from "@shared/kernel/keyMigrations.ts";
import { style } from "@shared/ui/style.ts";

export interface KeysMoveIo {
  line(s: string): void;
  error(s: string): void;
}

const defaultIo: KeysMoveIo = { line: out, error: printError };

const USAGE = `usage: regent keys move              list the pending key moves
       regent keys move <FROM> <TO>  move one`;

const TIMEOUT_MS = 15_000;

export function formatPending(rows: readonly KeyMigration[]): string[] {
  if (rows.length === 0) return ["no pending key moves."];
  const lines = [style.heading("pending key moves (names only)")];
  rows.forEach((row, i) => {
    const repoint = row.rebind ? style.grey(`  (also points ${row.provider} at ${row.to})`) : "";
    lines.push(`  ${i + 1}. ${row.from} → ${row.to}${repoint}`, `     ${style.grey(row.reason)}`);
  });
  const [first] = rows;
  lines.push("", style.grey(`move one: regent keys move ${first?.from} ${first?.to}`));
  return lines;
}

export function formatMoved(
  from: string,
  to: string,
  removed: boolean,
  row: KeyMigration | undefined,
): string[] {
  const lines = [`${style.pass("✓")} ${from} → ${to}`];
  if (row?.rebind) lines.push(`  ${row.provider} now reads ${to}`);
  lines.push(
    removed
      ? `  ${from} removed`
      : `  ${from} kept (something else still reads it, or ${to} already held a different key)`,
    style.grey("applies on your next chat / gateway start."),
  );
  return lines;
}

const badArgs = (args: readonly string[]): boolean =>
  !(args.length === 0 || args.length === 2) || args.some((a) => a.startsWith("-"));

/** The router's entry: a usage error answers before any deacon is spawned. */
export async function keysMove(profile: string, args: readonly string[]): Promise<number> {
  if (badArgs(args)) {
    printError(USAGE);
    return EXIT.usage;
  }
  return withClient(profile, (c) => keysMoveCommand(c, args));
}

export async function keysMoveCommand(
  client: IRpcClient,
  args: readonly string[],
  io: KeysMoveIo = defaultIo,
): Promise<number> {
  if (badArgs(args)) {
    io.error(USAGE);
    return EXIT.usage;
  }
  const listed = await client.call<unknown>("keys.migrations", {}, TIMEOUT_MS);
  if (args.length === 0) {
    if (!listed.ok) {
      io.error(`could not list key moves: ${listed.error.message}`);
      return EXIT.failure;
    }
    for (const l of formatPending(parseKeyMigrations(listed.value))) io.line(l);
    return EXIT.ok;
  }
  const [from = "", to = ""] = args.map((a) => a.trim().toUpperCase());
  // The row only enriches the message; the deacon decides what is pending.
  const row = listed.ok
    ? parseKeyMigrations(listed.value).find((m) => m.from === from && m.to === to)
    : undefined;
  const moved = await client.call<{ removed_from?: unknown }>(
    "keys.move",
    { from, to },
    TIMEOUT_MS,
  );
  if (!moved.ok) {
    io.error(moved.error.message);
    return EXIT.failure;
  }
  for (const l of formatMoved(from, to, moved.value.removed_from === true, row)) io.line(l);
  return EXIT.ok;
}
