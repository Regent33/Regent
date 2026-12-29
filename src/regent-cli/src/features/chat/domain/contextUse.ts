// What `/context` shows: how full the conversation is, and with what. Pure.
import type { ContextBudget } from "@features/chat/domain/chatPort.ts";
import { share, short } from "@features/insights/domain/usageReport.ts";
import { type Column, renderTable } from "@shared/ui/table.ts";
import { toolWords } from "@shared/utils/toolWords.ts";

const PARTS: Readonly<Record<string, string>> = {
  results: "What tools gave back",
  regent: "Regent's answers and steps",
  you: "Your messages",
  tools: "Tools it can use",
  instructions: "Regent's instructions",
  persona: "Who Regent is, and about you",
  memory: "Memory",
  skills: "List of skills",
};
const BAR = 30;
const MOST_TOOLS = 8;

/** `used`/`max` come from the last turn, for the time one is running; both are
 * 0 before the first. */
export function contextReport(used: number, max: number, budget: ContextBudget | null): string {
  const [full, room] = [budget?.used ?? used, budget?.max ?? max];
  if (room <= 0) return "Nothing sent yet, so nothing is filled.";
  const filled = Math.min(BAR, Math.round((full / room) * BAR));
  const head =
    `This chat fills ${short(full)} of ${short(room)} tokens (${share(full, room)}).\n` +
    `${"█".repeat(filled)}${"░".repeat(BAR - filled)}`;
  if (!budget) return head;
  const rows = Object.entries(budget.parts ?? {})
    .map(([name, tokens]) => ({ name: PARTS[name] ?? name, tokens }))
    .filter((row) => row.tokens > 0)
    .sort((a, b) => b.tokens - a.tokens);
  rows.push({ name: "Free", tokens: Math.max(0, room - full) });
  const columns = (title: string): Column<{ name: string; tokens: number }>[] => [
    { header: title, get: (r) => r.name.padEnd(28), flex: true, min: 14 },
    { header: "about", get: (r) => short(r.tokens), align: "right", min: 8 },
    { header: "of the room", get: (r) => share(r.tokens, room), align: "right" },
  ];
  const tools = (budget.tools ?? []).map((t) => ({
    name: toolWords(t.name),
    tokens: t.est_tokens,
  }));
  const rest = tools.slice(MOST_TOOLS);
  const others = {
    name: `${rest.length} other tools`,
    tokens: rest.reduce((sum, t) => sum + t.tokens, 0),
  };
  const biggest = rest.length > 1 ? [...tools.slice(0, MOST_TOOLS), others] : tools;
  const notes = [
    budget.compact_at ? `At ${short(budget.compact_at)} Regent shortens the older part.` : "",
    budget.tool_defs ? "" : "The tools and messages show once the turn ends.",
  ];
  return [
    head,
    renderTable(rows, columns("What fills it")).join("\n"),
    biggest.length > 0 ? renderTable(biggest, columns("Biggest tools")).join("\n") : "",
    notes.filter(Boolean).join("\n"),
  ]
    .filter(Boolean)
    .join("\n\n");
}
