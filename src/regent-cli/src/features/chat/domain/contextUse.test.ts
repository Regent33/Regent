import { expect, test } from "bun:test";
import { contextReport } from "@features/chat/domain/contextUse.ts";

/** Without the lines of the box, and one space between the columns. */
const words = (text: string) => text.replace(/[│─╭╮╰╯├┤┬┴┼]/g, " ").replace(/ +/g, " ");

const tools = Array.from({ length: 11 }, (_, i) => ({ name: `tool_${i}`, est_tokens: 100 }));

test("says how full the chat is and with what, the biggest first", () => {
  const text = words(
    contextReport(1, 1, {
      used: 50_000,
      max: 200_000,
      compact_at: 160_000,
      parts: { instructions: 7_000, tools: 12_000, results: 30_000, you: 1_000, memory: 0 },
      tools: [{ name: "terminal", est_tokens: 900 }, ...tools],
      tool_defs: { est_tokens: 12_000 },
    }),
  );
  expect(text).toStartWith("This chat fills 50.0K of 200.0K tokens (25%).\n████████░░");
  const at = (words: string) => text.indexOf(words);
  expect(at("What tools gave back 30.0K 15%")).toBeGreaterThan(0);
  expect(at("Tools it can use 12.0K 6%")).toBeGreaterThan(at("What tools gave back"));
  expect(at("Free 150.0K 75%")).toBeGreaterThan(at("Your messages 1.0K"));
  expect(text).not.toContain("Memory");
  expect(at("Run a command 900")).toBeGreaterThan(0);
  expect(text).toContain("4 other tools 400");
  expect(text).toContain("At 160.0K Regent shortens the older part.");
});

test("works before the first turn, during one, and without the breakdown", () => {
  expect(contextReport(0, 0, null)).toBe("Nothing sent yet, so nothing is filled.");
  expect(contextReport(10, 100, null)).toStartWith("This chat fills 10 of 100 tokens (10%).");
  const busy = words(contextReport(10, 100, { parts: { instructions: 9 }, tool_defs: null }));
  expect(busy).toContain("Regent's instructions 9 9%");
  expect(busy).toContain("once the turn ends");
});
