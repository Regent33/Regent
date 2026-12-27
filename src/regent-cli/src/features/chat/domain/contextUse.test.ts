import { expect, test } from "bun:test";
import { contextReport } from "@features/chat/domain/contextUse.ts";

const segments = [
  { name: "system_prompt", est_tokens: 3100 },
  { name: "memory", est_tokens: 0 },
];

test("says how full the chat is and what every message carries, biggest first", () => {
  const text = contextReport(16_100, 200_000, { segments, tool_defs: { est_tokens: 4200 } });
  expect(text).toBe(
    "This chat fills 16.1K of 200.0K tokens (8%).\n\n" +
      "Every message carries about 7.3K before your words:\n" +
      "    4.2K  tools\n    3.1K  system prompt",
  );
});

test("works before the first turn, during one, and without the breakdown", () => {
  expect(contextReport(0, 0, null)).toBe("Nothing sent yet, so nothing is filled.");
  const busy = contextReport(10, 100, { segments, tool_defs: null });
  expect(busy).toContain("about 3.1K");
  expect(busy).toContain("once the turn ends");
});
