// What was said in a chat you open again. It opened as if it were new, with a
// welcome and not one line of what was there.
import { type ChatState, initialChatState, type TranscriptEntry } from "./transcript.ts";

/** Older ones stay in the chat; they only don't fill the window. */
const SHOWN = 40;

const note = (byUser: boolean): TranscriptEntry => ({
  id: 0,
  kind: "note",
  text: byUser ? "interrupted" : "the answer broke off here",
});

/** `session.history` rows as lines of the transcript, the newest ones. */
export function fromHistory(rows: unknown): TranscriptEntry[] {
  const said = (Array.isArray(rows) ? rows : []).flatMap((row): TranscriptEntry[] => {
    const { role, text, tool_calls, stopped } = row as Record<string, unknown>;
    const tools = Array.isArray(tool_calls) ? tool_calls.map(String) : [];
    const words = typeof text === "string" ? text.trim() : "";
    if (role === "user") return words === "" ? [] : [{ id: 0, kind: "user", text: words }];
    if (role !== "assistant") return [];
    // The engine's own word for "it never came", not something Regent said.
    if (words.startsWith("(no reply")) return [note(words.includes("interrupted"))];
    return [
      ...(words === ""
        ? []
        : [{ id: 0, kind: "assistant" as const, text: words, final: tools.length === 0 }]),
      ...tools.map((tool) => ({ id: 0, kind: "tool" as const, tool })),
      ...(typeof stopped === "string" ? [note(stopped === "user")] : []),
    ];
  });
  return said.slice(-SHOWN).map((entry, id) => ({ ...entry, id }));
}

export function startingWith(before: readonly TranscriptEntry[]): ChatState {
  return { ...initialChatState, entries: before, nextId: before.length };
}
