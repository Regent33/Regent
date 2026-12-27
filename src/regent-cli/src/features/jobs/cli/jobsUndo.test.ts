import { expect, test } from "bun:test";
import { changeLines } from "@features/jobs/cli/jobsUndo.ts";

// `regent jobs diff` / `undo` say what changed per file, point at git when the
// folder is a repo, and always say what undo cannot cover.
test("changes print per file with the git hint and the terminal ceiling", () => {
  const lines = changeLines(
    [
      { path: "D:/quiz/a.txt", change: "modified" },
      { path: "D:/quiz/b.txt", change: "created" },
    ],
    "abc123",
    "Changes it made through the terminal are not captured.",
  ).join("\n");
  expect(lines).toContain("modified  D:/quiz/a.txt");
  expect(lines).toContain("created   D:/quiz/b.txt");
  expect(lines).toContain("git diff abc123");
  expect(lines).toContain("terminal");
});

test("no changes says so instead of printing an empty list", () => {
  expect(changeLines([], null, "note").join("\n")).toContain("no file changes");
});
