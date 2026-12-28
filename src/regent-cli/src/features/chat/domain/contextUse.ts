// What `/context` shows: how full the conversation is, and what every request
// starts with before a word of it. Pure.
import type { ContextBudget } from "@features/chat/domain/chatPort.ts";

const short = (n: number) => (n >= 1000 ? `${(n / 1000).toFixed(1)}K` : String(n));

/** `used`/`max` come from the last turn; both are 0 before the first. */
export function contextReport(used: number, max: number, budget: ContextBudget | null): string {
  const full =
    max > 0
      ? `This chat fills ${short(used)} of ${short(max)} tokens (${Math.round((used / max) * 100)}%).`
      : "Nothing sent yet, so nothing is filled.";
  if (!budget) return full;
  const parts = budget.segments.map((s) => ({ name: s.name, tokens: s.est_tokens }));
  if (budget.tool_defs) parts.push({ name: "tools", tokens: budget.tool_defs.est_tokens });
  parts.sort((a, b) => b.tokens - a.tokens);
  const total = parts.reduce((sum, part) => sum + part.tokens, 0);
  const rows = parts
    .filter((part) => part.tokens > 0)
    .map((part) => `  ${short(part.tokens).padStart(6)}  ${part.name.replaceAll("_", " ")}`);
  const tools = budget.tool_defs ? "" : "\n(the tools' share shows once the turn ends)";
  return `${full}\n\nEvery message carries about ${short(total)} before your words:\n${rows.join("\n")}${tools}`;
}
