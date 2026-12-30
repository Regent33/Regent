import { expect, test } from "bun:test";
import { lastReply, preview, turnCount } from "./history.ts";
import type { TranscriptEntry } from "./transcript.ts";

test("the last reply is the last final answer, not a preamble before a tool", () => {
  const entries: TranscriptEntry[] = [
    { id: 0, kind: "user", text: "hi" },
    { id: 1, kind: "assistant", text: "first answer", final: true },
    { id: 2, kind: "user", text: "more" },
    { id: 3, kind: "assistant", text: "let me look", final: false },
    { id: 4, kind: "tool", tool: "read_file" },
    { id: 5, kind: "assistant", text: "second answer", final: true },
    { id: 6, kind: "note", text: "a note" },
  ];
  expect(lastReply(entries)).toBe("second answer");
});

test("with no final answer yet, the last words; with none at all, null", () => {
  expect(lastReply([{ id: 0, kind: "assistant", text: "thinking aloud", final: false }])).toBe(
    "thinking aloud",
  );
  expect(lastReply([{ id: 0, kind: "user", text: "hi" }])).toBeNull();
});

test("/undo takes 1 to 50 turns", () => {
  expect(turnCount("")).toBe(1);
  expect(turnCount("3")).toBe(3);
  expect(turnCount("-2")).toBe(1);
  expect(turnCount("900")).toBe(50);
});

test("a preview is the first line, cut short", () => {
  expect(preview("fix the bug\nin @file:a.ts")).toBe("fix the bug");
  expect(preview("abcdefgh", 5)).toBe("abcd…");
});
