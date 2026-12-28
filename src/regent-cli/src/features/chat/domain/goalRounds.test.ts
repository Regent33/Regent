import { expect, test } from "bun:test";
import { type ChatState, initialChatState, reduceChat } from "@features/chat/domain/transcript.ts";

const event = (method: string, params: Record<string, unknown> = {}) =>
  ({ type: "deaconEvent", method, params }) as const;
const run = (...actions: Parameters<typeof reduceChat>[1][]): ChatState =>
  actions.reduce(reduceChat, initialChatState);
const texts = (s: ChatState) => s.entries.map((e) => ("text" in e ? e.text : e.kind));

test("each round of a goal keeps its reply, with what the check said between them", () => {
  const start = "The test suite still has failures in the parser";
  const s = run(
    { type: "userMessage", text: "/goal tests pass" },
    event("message.complete", { reply: `${start}.` }),
    event("goal.progress", { state: "going_on", note: "two fail", turn: 1, of: 10 }),
    event("message.complete", { reply: `${start}, now fixed.` }),
    event("goal.progress", { state: "met", note: "all pass", turn: 2, of: 10 }),
    event("turn.complete"),
  );
  expect(texts(s)).toEqual([
    "/goal tests pass",
    `${start}.`,
    "↻ not there yet (round 1 of 10): two fail",
    `${start}, now fixed.`,
    "✓ goal met: all pass",
  ]);
  expect(s.phase).toBe("idle");
});

test("an unknown kind of progress is ignored", () => {
  expect(texts(run(event("goal.progress", { state: "new_kind", note: "x" })))).toEqual([]);
});

test("a prompt the engine turned down doesn't leave the chat busy", () => {
  const s = run({ type: "userMessage", text: "/with x" }, { type: "refused", text: "⚠ usage" });
  expect(s.phase).toBe("idle");
  expect(texts(s)).toEqual(["/with x", "⚠ usage"]);
});
