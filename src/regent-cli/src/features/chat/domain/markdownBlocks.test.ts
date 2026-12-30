import { expect, test } from "bun:test";
import { listItem, parseBlocks, tailLines } from "./markdownBlocks.ts";

const kinds = (text: string) => parseBlocks(text).map((b) => [b.kind, b.lang ?? "", b.lines]);

test("fenced code is one block without its fences, with its language", () => {
  expect(kinds("Do:\n```ts\nconst a = 1;\n\n| not | a table |\n```\nDone")).toEqual([
    ["text", "", ["Do:"]],
    ["code", "ts", ["const a = 1;", "", "| not | a table |"]],
    ["text", "", ["Done"]],
  ]);
  expect(kinds("```\nplain\n```")).toEqual([["code", "", ["plain"]]]);
});

test("a fence in a list loses its indent, a longer one holds a shorter one, an open one runs on", () => {
  expect(kinds("1. so:\n   ```sh\n   ls\n     -la\n   ```")).toEqual([
    ["text", "", ["1. so:"]],
    ["code", "sh", ["ls", "  -la"]],
  ]);
  expect(kinds("````md\n```\nx\n```\n````")).toEqual([["code", "md", ["```", "x", "```"]]]);
  expect(kinds("~~~\nstill writing")).toEqual([["code", "", ["still writing"]]]);
  // One line of code between three backticks is not the start of a block.
  expect(kinds("```ls``` lists")).toEqual([["text", "", ["```ls``` lists"]]]);
});

test("tables are still tables", () => {
  expect(kinds("a\n| x | y |\n|---|---|\n| 1 | 2 |\nb").map(([kind]) => kind)).toEqual([
    "text",
    "table",
    "text",
  ]);
  // A rule across the page after a table is not a row of it.
  expect(kinds("| x |\n|---|\n| 1 |\n---")).toEqual([
    ["table", "", ["| x |", "|---|", "| 1 |"]],
    ["text", "", ["---"]],
  ]);
});

test("a numbered item keeps its number, a point becomes a bullet", () => {
  expect(listItem("10. The tenth")).toEqual({ mark: "10.", text: "The tenth", indent: "" });
  expect(listItem("  2) two")).toEqual({ mark: "2)", text: "two", indent: "  " });
  expect(listItem("- a point")?.mark).toBe("•");
  expect(listItem("2026 was good")).toBeUndefined();
});

test("the live preview's cut never turns code into words, or words into code", () => {
  const text = "Look:\n```py\na\nb\nc\n```\nend";
  expect(tailLines(text, 4)).toBe("```py\nb\nc\n```\nend");
  expect(tailLines(text, 1)).toBe("end");
  expect(tailLines("a\nb", 5)).toBe("a\nb");
});
