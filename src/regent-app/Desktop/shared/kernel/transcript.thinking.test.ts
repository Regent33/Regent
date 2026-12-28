import { expect, test } from "bun:test";
import { emptyTranscript, reduceTranscript, type ChatEvent } from "./transcript";

const run = (...events: ChatEvent[]) => events.reduce(reduceTranscript, emptyTranscript).items;
const thinking = [
  { type: "submitted", text: "Hi" },
  { type: "thinking", text: "Let me ", ms: 900 },
  { type: "thinking", text: "see.", ms: 12_400 },
] as const;
const thought = { kind: "thinking", text: "Let me see.", ms: 12_400 };

test("thinking grows in one row while the model thinks", () => {
  expect(run(...thinking).slice(1)).toEqual([{ ...thought, live: true }]);
});

test("it folds where the answer, a tool or the end comes, and stays above the answer", () => {
  expect(run(...thinking, { type: "delta", text: "Hello" }).slice(1)).toEqual([
    thought,
    { kind: "assistant", text: "Hello", streaming: true },
  ]);
  const enders: ChatEvent[] = [{ type: "tool-start", name: "ls" }, { type: "ended" }, { type: "failed", message: "x" }];
  for (const event of enders) expect(run(...thinking, event)[1]).toEqual(thought);
  expect(run(...thinking, { type: "delta", text: "Hel" }, { type: "reply", text: "Hello" }).slice(1)).toEqual([
    thought,
    { kind: "assistant", text: "Hello", streaming: false },
  ]);
});

test("a second thought in the same turn is its own row", () => {
  const items = run(...thinking, { type: "tool-start", name: "ls" }, { type: "thinking", text: "Then", ms: 500 });
  expect(items.map((item) => item.kind)).toEqual(["user", "thinking", "tool", "thinking"]);
  expect(items.at(-1)).toEqual({ kind: "thinking", text: "Then", ms: 500, live: true });
});
