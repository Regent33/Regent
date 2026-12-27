import { describe, expect, test } from "bun:test";
import { findPaths } from "./pathDetect.ts";

const paths = (text: string, codeSpan = false) => findPaths(text, { codeSpan }).map((m) => m.path);

describe("findPaths", () => {
  test("a Windows path with spaces in a folder name, then prose", () => {
    const text =
      "Saved to C:\\Users\\Sam Rivera\\.regent\\artifacts\\report\\plan.pdf and opened it.";
    expect(paths(text)).toEqual([
      "C:\\Users\\Sam Rivera\\.regent\\artifacts\\report\\plan.pdf",
    ]);
  });

  test("each match is exactly its slice of the text", () => {
    const text = "see (C:\\x\\a.pdf), then ~/notes/b.md.";
    for (const m of findPaths(text)) expect(text.slice(m.start, m.end)).toBe(m.path);
    expect(paths(text)).toEqual(["C:\\x\\a.pdf", "~/notes/b.md"]);
  });

  test("double and single quotes hold a path with spaces", () => {
    expect(paths('open "C:\\Program Files\\App\\read me.txt" now')).toEqual([
      "C:\\Program Files\\App\\read me.txt",
    ]);
    expect(paths("it's at 'D:/My Work/final cut.mp4' and it's done")).toEqual([
      "D:/My Work/final cut.mp4",
    ]);
  });

  test("trailing punctuation, an unmatched paren and a line:col stay outside", () => {
    expect(paths("Wrote C:\\out\\deck.pptx.")).toEqual(["C:\\out\\deck.pptx"]);
    expect(paths("Done (see C:\\out\\deck.pptx)!")).toEqual(["C:\\out\\deck.pptx"]);
    expect(paths("error in src/app.ts:42:7, fix it")).toEqual(["src/app.ts"]);
    expect(paths("C:\\Program Files\\Tool (beta)\\t.exe")).toEqual([
      "C:\\Program Files\\Tool (beta)\\t.exe",
    ]);
  });

  test("backticks in plain text delimit a path, a bare file name included", () => {
    expect(paths("I made `C:\\a b\\c.docx` and `report.pdf`.")).toEqual([
      "C:\\a b\\c.docx",
      "report.pdf",
    ]);
  });

  test("home paths, either separator", () => {
    expect(paths("look in ~/.regent/artifacts/x.png or ~\\Desktop\\y.txt")).toEqual([
      "~/.regent/artifacts/x.png",
      "~\\Desktop\\y.txt",
    ]);
  });

  test("relative paths need a separator plus a file name or a trailing slash", () => {
    expect(paths("edit src/features/chat/a.tsx and ./notes.md, ../up/b.rs")).toEqual([
      "src/features/chat/a.tsx",
      "./notes.md",
      "../up/b.rs",
    ]);
    expect(paths("the docs/ folder")).toEqual(["docs/"]);
    expect(paths("and/or, 1/2, km/h, TCP/IP, w/o")).toEqual([]);
  });

  test("POSIX absolute paths need two segments; slash commands do not match", () => {
    expect(paths("run /help or look in /usr/local/bin today")).toEqual(["/usr/local/bin"]);
  });

  test("URLs never match, file URLs included", () => {
    expect(
      paths(
        "see https://example.com/a/b.pdf, file:///C:/x/y.pdf, www.site.org/x/y.html and http://h/c:/z.txt",
      ),
    ).toEqual([]);
  });

  test("a control character ends a path, so no escape rides into a link", () => {
    expect(paths("C:\\x\\a.pdf\u001b]8;;evil\u0007")).toEqual(["C:\\x\\a.pdf"]);
    expect(paths("C:\\x\\a\u001b.pdf", true)).toEqual(["C:\\x\\a"]);
  });

  test("network paths are never proposed", () => {
    expect(paths("copy \\\\server\\share\\a.pdf and //host/x/y.pdf")).toEqual([]);
  });

  test("a path inside a fenced code block, one per line", () => {
    const block = "```text\nC:\\Users\\me\\out\\a.mp4\n~/b/c.png\n```";
    expect(paths(block)).toEqual(["C:\\Users\\me\\out\\a.mp4", "~/b/c.png"]);
  });

  test("a code span is taken whole when it is a path", () => {
    expect(paths("C:\\My Files\\v 2\\clip.mov", true)).toEqual(["C:\\My Files\\v 2\\clip.mov"]);
    expect(paths("plan.pdf", true)).toEqual(["plan.pdf"]);
    expect(paths("src/app.ts:12", true)).toEqual(["src/app.ts"]);
    expect(paths("useState()", true)).toEqual([]);
    expect(paths("npm run build", true)).toEqual([]);
    expect(paths("cd C:\\work\\repo", true)).toEqual(["C:\\work\\repo"]);
  });

  test("a sentence after a file-like segment is not swallowed", () => {
    expect(paths("C:\\x\\plan.pdf and notes.txt")).toEqual(["C:\\x\\plan.pdf"]);
    expect(paths("C:\\x\\folder and then")).toEqual(["C:\\x\\folder"]);
  });
});
