import { expect, test } from "bun:test";
import { fitColumns, parseInline } from "./Markdown.tsx";

test("underscores inside a path are not italics, so the path stays whole", () => {
  expect(parseInline("saved C:\\my_dir\\file_name.txt now")).toEqual([
    { text: "saved C:\\my_dir\\file_name.txt now" },
  ]);
  expect(parseInline("see src/my_mod/a_b.rs")).toEqual([{ text: "see src/my_mod/a_b.rs" }]);
});

test("word-level emphasis still works", () => {
  expect(parseInline("an _italic_ and __bold__ word")).toEqual([
    { text: "an " },
    { text: "italic", italic: true },
    { text: " and " },
    { text: "bold", bold: true },
    { text: " word" },
  ]);
});

test("a link is its words and its address, without the brackets", () => {
  expect(parseInline("see [the docs](https://example.com/a_b) now")).toEqual([
    { text: "see " },
    { text: "the docs (https://example.com/a_b)" },
    { text: " now" },
  ]);
});

test("a table gives way where it is widest, and no further than it must", () => {
  expect(fitColumns([10, 60, 8], 80)).toEqual([10, 58, 8]);
  expect(fitColumns([10, 20, 8], 80)).toEqual([10, 20, 8]);
  expect(fitColumns([40, 40], 42)).toEqual([20, 20]);
  expect(fitColumns([9, 9, 9], 5)).toEqual([4, 4, 4]);
});
