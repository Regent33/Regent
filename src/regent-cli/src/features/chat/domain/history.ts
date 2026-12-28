// What the chat's own commands need from the transcript (W2). Pure.
import type { ChatState, TranscriptEntry } from "@features/chat/domain/transcript.ts";

/** `/undo 3` → 3; anything odd → 1; never more than 50 (the deacon's cap). */
export function turnCount(arg: string): number {
  return Math.min(50, Math.max(1, Number.parseInt(arg, 10) || 1));
}

/** A message's first line, short enough for a one-line note. */
export function preview(text: string, max = 60): string {
  const line = text.trim().split("\n")[0] ?? "";
  return line.length <= max ? line : `${line.slice(0, max - 1)}…`;
}

/** The last thing Regent said: its last final reply, else its last words. */
export function lastReply(entries: readonly TranscriptEntry[]): string | null {
  let fallback: string | null = null;
  for (let i = entries.length - 1; i >= 0; i--) {
    const e = entries[i];
    if (e?.kind !== "assistant" || !e.text.trim()) continue;
    if (e.final) return e.text;
    fallback ??= e.text;
  }
  return fallback;
}

/** `/thinking`: what the model is thinking, else what it thought last. */
export function lastThought(state: ChatState): string | null {
  const last = state.entries.findLast((e) => e.kind === "thought");
  return state.thinking?.text ?? last?.text ?? null;
}
