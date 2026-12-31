// `/context` and `/compact` in the terminal, with the keys they are used by.
import { expect, test } from "bun:test";
import { cells } from "@features/chat/presentation/components/ContextPanel.tsx";
import { chatRig, KEY } from "./chatRig.tsx";

const tools = Array.from({ length: 11 }, (_, i) => ({ name: `tool_${i}`, est_tokens: 100 }));
const full = {
  used: 50_000,
  max: 200_000,
  compact_at: 160_000,
  parts: { instructions: 7_000, tools: 12_000, results: 30_000, you: 1_000, memory: 0 },
  tools: [{ name: "terminal", est_tokens: 900 }, ...tools],
  lists: { memory: [{ name: "The cat is called Miso", est_tokens: 12 }] },
  tool_defs: { est_tokens: 12_000 },
};
const plain = (text: string) => text.replace(/ +/g, " ");

test("shows what fills the chat, folds, and gives the keys back when closed", async () => {
  const rig = chatRig({ "context.budget": () => full });
  try {
    await rig.press("/context", KEY.enter);
    const said = plain(rig.look());
    expect(said).toContain(
      `${(50_000).toLocaleString()} / ${(200_000).toLocaleString()} tokens (25%)`,
    );
    expect(said.indexOf("What tools gave back 30.0K 15.0%")).toBeGreaterThan(0);
    expect(said).toContain("Free 110.0K 55.0%");
    expect(said).toContain("Kept free for shortening 40.0K 20.0%");
    expect(said).not.toContain("Run a command");
    expect(said).not.toContain("Skills 0");
    await rig.press(KEY.down, KEY.enter);
    const opened = plain(rig.look());
    expect(opened).toContain("Run a command 900");
    expect(opened).toContain("4 others 400");
    await rig.press(KEY.esc, "hello", KEY.enter);
    expect(rig.calls.at(-1)?.[1]).toMatchObject({ text: "hello" });
  } finally {
    rig.end();
  }
});

test("c and /compact shorten it, and say so", async () => {
  let budget = full;
  const rig = chatRig({
    "context.budget": () => budget,
    "session.compact": () => {
      if (budget.used === 20_000) return { compacted: false };
      budget = { ...full, used: 20_000 };
      return { compacted: true, before: 50_000, after: 20_000 };
    },
  });
  try {
    await rig.press("/context", KEY.enter);
    rig.look();
    await rig.press("c");
    const said = plain(rig.look());
    expect(said).toContain("shortened from 50.0K to 20.0K tokens; all of it stays in the chat");
    expect(said).toContain("tokens (10%)");
    await rig.press(KEY.esc, "/compact", KEY.enter);
    expect(rig.look()).toContain("nothing old enough");
    expect(rig.asked("session.compact")).toBe(2);
  } finally {
    rig.end();
  }
});

test("before the first answer there is nothing to show; during one, only what is known", async () => {
  let budget: object = {};
  const rig = chatRig({ "context.budget": () => budget });
  try {
    await rig.press("/context", KEY.enter);
    expect(rig.look()).toContain("Nothing sent yet");
    rig.say("turn.usage", { context_tokens: 50, max_context_tokens: 200, model: "mine/m1" });
    budget = { parts: { instructions: 9 }, tool_defs: null };
    await rig.press("/context", KEY.enter);
    const said = plain(rig.look());
    expect(said).toContain("50 / 200 tokens (25%)");
    expect(said).toContain("once the answer is done");
  } finally {
    rig.end();
  }
});

test("the bar is as wide as it should be, and the smallest part still shows", () => {
  const size = cells([0.3, 0.001, 0.55, 0.149], 64);
  expect(size.reduce((sum, n) => sum + n, 0)).toBe(64);
  expect(size[1]).toBe(1);
  expect(cells([], 64)).toEqual([]);
});
