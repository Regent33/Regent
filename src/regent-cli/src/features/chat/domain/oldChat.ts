// What was said in a chat you open again. It opened as if it were new, with a
// welcome and not one line of what was there.
import { COPY } from "@app/config/brand.ts";
import { stepOf } from "./steps.ts";
import { type ChatState, initialChatState, type TranscriptEntry } from "./transcript.ts";

/** Older ones stay in the chat; they only don't fill the window. */
const SHOWN = 40;

const note = (byUser: boolean): TranscriptEntry => ({
  id: 0,
  kind: "note",
  text: byUser ? "interrupted" : "the answer broke off here",
});

type Fields = Record<string, unknown>;
const list = (value: unknown): Fields[] => (Array.isArray(value) ? value.map(Object) : []);

/** A stored call as it stood there while he worked; a coding task's own come behind it. */
function called(call: Fields): TranscriptEntry[] {
  const name = String(call.name ?? "");
  return [
    {
      id: 0,
      kind: "tool",
      tool: COPY.toolStep(name, 0),
      ...stepOf(call),
      ...(call.is_error === true ? { end: "failed" as const } : {}),
    },
    ...list(call.steps).flatMap(called),
  ];
}

/** `session.history` rows as lines of the transcript, the newest ones. */
export function fromHistory(rows: unknown): TranscriptEntry[] {
  const said = (Array.isArray(rows) ? rows : []).flatMap((row): TranscriptEntry[] => {
    const { role, text, tool_calls, tool_call_details, stopped } = row as Fields;
    // An older engine only names them.
    const names = Array.isArray(tool_calls) ? tool_calls.map((name) => ({ name })) : [];
    const details = list(tool_call_details);
    const tools = details.length > 0 ? details : names;
    const words = typeof text === "string" ? text.trim() : "";
    if (role === "user") return words === "" ? [] : [{ id: 0, kind: "user", text: words }];
    if (role !== "assistant") return [];
    // The engine's own word for "it never came", not something Regent said.
    if (words.startsWith("(no reply")) return [note(words.includes("interrupted"))];
    return [
      ...(words === ""
        ? []
        : [{ id: 0, kind: "assistant" as const, text: words, final: tools.length === 0 }]),
      ...tools.flatMap(called),
      ...(typeof stopped === "string" ? [note(stopped === "user")] : []),
    ];
  });
  return said.slice(-SHOWN).map((entry, id) => ({ ...entry, id }));
}

export function startingWith(before: readonly TranscriptEntry[]): ChatState {
  return { ...initialChatState, entries: before, nextId: before.length };
}
