import { expect, test } from "bun:test";
import type { TranscriptEntry } from "@features/chat/domain/transcript.ts";
import { hidden } from "@features/chat/presentation/components/Transcript.tsx";

test("focus hides Regent's steps, never what was said, asked or went wrong", () => {
  const entries: TranscriptEntry[] = [
    { id: 0, kind: "user", text: "hi" },
    { id: 1, kind: "assistant", text: "let me look", final: false },
    { id: 2, kind: "tool", tool: "read_file" },
    { id: 3, kind: "tool", tool: "read_file", end: "failed" },
    { id: 4, kind: "approvalAsk", tool: "terminal", action: "rm x" },
    { id: 5, kind: "assistant", text: "done", final: true },
  ];
  const shown = (focus: boolean) =>
    entries.filter((e) => !hidden(e, { focus, times: false })).map((e) => e.id);
  expect(shown(false)).toEqual([0, 1, 2, 3, 4, 5]);
  expect(shown(true)).toEqual([0, 3, 4, 5]);
});
