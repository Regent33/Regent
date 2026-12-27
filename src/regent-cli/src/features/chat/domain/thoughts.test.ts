import { expect, test } from "bun:test";
import { ASK_INITIAL, reduceAsk } from "@features/ask/domain/askRun.ts";
import { lastReply, lastThought } from "./history.ts";
import { type ChatState, initialChatState, reduceChat } from "./transcript.ts";

const run = (events: [string, Record<string, unknown>?][]): ChatState =>
  events.reduce(
    (state, [method, params = {}]) => reduceChat(state, { type: "deaconEvent", method, params }),
    initialChatState,
  );

const thinking: [string, Record<string, unknown>][] = [
  ["thinking.delta", { text: "Let me ", ms: 900 }],
  ["thinking.delta", { text: "see.", ms: 12_400 }],
];

test("thinking is shown while it runs and folds when the answer starts", () => {
  const live = run(thinking);
  expect(live.thinking).toEqual({ text: "Let me see.", ms: 12_400 });
  expect(live.entries).toEqual([]);

  const answered = run([...thinking, ["message.delta", { text: "Hello" }]]);
  expect(answered.thinking).toBeNull();
  expect(answered.streaming).toBe("Hello");
  expect(answered.entries).toMatchObject([{ kind: "thought", text: "Let me see.", ms: 12_400 }]);
});

test("a thought folds before whatever comes next, and is never part of the reply", () => {
  for (const next of ["tool.start", "message.complete", "turn.complete", "turn.interrupted"]) {
    const state = run([...thinking, [next, { reply: "Done", tool: "ls" }]]);
    expect(state.thinking).toBeNull();
    expect(state.entries[0]?.kind).toBe("thought");
    expect(lastReply(state.entries) ?? "").not.toContain("Let me");
  }
});

test("the last thought can be opened, also while it runs", () => {
  expect(lastThought(initialChatState)).toBeNull();
  expect(lastThought(run(thinking))).toBe("Let me see.");
  expect(lastThought(run([...thinking, ["turn.complete"]]))).toBe("Let me see.");
});

test("a headless run never answers with its thinking", () => {
  const state = reduceAsk(ASK_INITIAL, "thinking.delta", { text: "Let me see." });
  expect(state.answer).toBe("");
});
