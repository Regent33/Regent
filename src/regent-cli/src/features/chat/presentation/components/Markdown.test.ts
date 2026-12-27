import { expect, test } from "bun:test";
import { parseInline } from "./Markdown.tsx";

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
