import { expect, test } from "bun:test";
import { type ChatState, initialChatState, reduceChat } from "./transcript.ts";

type Action = Parameters<typeof reduceChat>[1];
const run = (actions: Action[]): ChatState => actions.reduce(reduceChat, initialChatState);
const event = (method: string, params: Record<string, unknown> = {}) =>
  ({ type: "deaconEvent", method, params }) as const;

// A background job's question ran out unseen: it came from another session, and
// the terminal looked away (owner, 2026-12-29).
test("a question from elsewhere leaves the chat as it was", () => {
  const ask = event("approval.request", { tool: "blender__look", card: "c-1", elsewhere: true });
  const yes = { type: "approvalResolved", approved: true } as const;
  expect(run([ask]).phase).toBe("approving");
  expect(run([ask]).approval?.card).toBe("c-1");
  expect(run([ask, yes]).phase).toBe("idle");
  const busy = { type: "userMessage", text: "hi" } as const;
  expect(run([busy, ask, yes]).phase).toBe("busy");
  // The chat's own turn ends meanwhile: the question is still up.
  const after = run([busy, ask, event("turn.complete")]);
  expect(after.phase).toBe("approving");
  expect(reduceChat(after, yes).phase).toBe("idle");
});
