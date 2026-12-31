import { expect, test } from "bun:test";
import { fromHistory, startingWith } from "./oldChat.ts";
import { reduceChat } from "./transcript.ts";

test("an old chat opens with what was said in it", () => {
  const before = fromHistory([
    { role: "user", text: "Plan a trip", tool_calls: [] },
    { role: "assistant", text: "Let me look.", tool_calls: ["web_search"] },
    { role: "assistant", text: "Three days, then.", tool_calls: [] },
  ]);
  expect(before).toEqual([
    { id: 0, kind: "user", text: "Plan a trip" },
    { id: 1, kind: "assistant", text: "Let me look.", final: false },
    { id: 2, kind: "tool", tool: "Web search" },
    { id: 3, kind: "assistant", text: "Three days, then.", final: true },
  ]);
  // The next message goes under them, with a number of its own.
  const next = reduceChat(startingWith(before), { type: "userMessage", text: "And food?" });
  expect(next.entries.at(-1)).toMatchObject({ id: 4, kind: "user", text: "And food?" });
});

test("a long one shows its end, and anything odd is left out", () => {
  const many = Array.from({ length: 90 }, (_, i) => ({ role: "user", text: `line ${i}` }));
  const shown = fromHistory(many);
  expect(shown).toHaveLength(40);
  expect(shown.at(-1)).toMatchObject({ id: 39, text: "line 89" });
  expect(fromHistory(null)).toEqual([]);
  expect(
    fromHistory([
      { role: "system", text: "x" },
      { role: "user", text: " " },
    ]),
  ).toEqual([]);
});

test("a stopped answer keeps its words, and says that it was stopped", () => {
  const shown = fromHistory([
    { role: "assistant", text: "Once upon a time", stopped: "user" },
    { role: "assistant", text: "Two", stopped: "broke" },
    { role: "assistant", text: "(no reply — the user interrupted me before I answered)" },
  ]);
  expect(shown.map((entry) => ("text" in entry ? entry.text : ""))).toEqual([
    "Once upon a time",
    "interrupted",
    "Two",
    "the answer broke off here",
    "interrupted",
  ]);
});

test("a coding task opens again with its steps", () => {
  const edit = { kind: "replace", path: "a.ts", before: "one\n", after: "two\n" };
  const steps = [
    { name: "read_file", args_summary: '{"path":"gone.md"}', is_error: true },
    { name: "file_edit", args_detail: edit },
  ];
  const shown = fromHistory([
    {
      role: "assistant",
      text: "",
      tool_calls: ["code_task"],
      tool_call_details: [{ name: "code_task", steps }],
    },
  ]);
  expect(shown.map((entry) => entry.kind)).toEqual(["tool", "tool", "tool"]);
  expect(shown[1]).toMatchObject({ on: "gone.md", end: "failed" });
  expect(shown[2]).toMatchObject({ on: "a.ts", adds: 1, dels: 1 });
});
