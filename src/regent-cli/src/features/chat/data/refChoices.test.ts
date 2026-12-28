// The start screen promises "@ for a file or a page", and typing it showed nothing.
import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { findRefs, refAt } from "@features/chat/domain/refs.ts";
import { refChoices } from "./refChoices.ts";

const cwd = mkdtempSync(join(tmpdir(), "regent-at-"));
afterAll(() => rmSync(cwd, { recursive: true, force: true }));
for (const folder of ["src", "my notes", "node_modules"]) mkdirSync(join(cwd, folder));
for (const file of ["readme.md", "Report 1.txt", ".hidden", "server.pem", "src/main.ts"])
  writeFileSync(join(cwd, file), "x");

const names = (typed: string) => refChoices(typed, cwd, cwd).map((c) => c.name);

test("@ offers files, folders and the other references; keys and hidden files stay out", () => {
  expect(names("")).toEqual([
    ...["@my notes/", "@readme.md", "@Report 1.txt", "@src/"],
    ...["@url:", "@diff", "@staged", "@git:"],
  ]);
  expect(names("RE")).toEqual(["@readme.md", "@Report 1.txt"]);
  expect(names(".h")).toEqual(["@.hidden"]);
  expect(names("di")).toEqual(["@diff"]);
  expect(names("nothing/like/it")).toEqual([]);
});

test("a folder opens, and what is chosen is a reference the message understands", () => {
  const [folder] = refChoices("sr", cwd, cwd);
  expect(folder?.put).toBe("@src/");
  const [whole, file] = refChoices("src/", cwd, cwd);
  expect(findRefs(whole?.put ?? "")).toMatchObject([{ kind: "folder", arg: "src" }]);
  expect(findRefs(file?.put ?? "")).toMatchObject([{ kind: "file", arg: "src/main.ts" }]);
  const [spaced] = refChoices("rep", cwd, cwd);
  expect(findRefs(spaced?.put ?? "")).toMatchObject([{ kind: "file", arg: "Report 1.txt" }]);
  const open = refChoices("my", cwd, cwd)[0]?.put ?? "";
  expect(refAt(open, open.length)).toEqual({ from: 0, typed: '"my notes/' });
});

test("only an @ that starts a word, right before the cursor", () => {
  expect(refAt("see @re", 7)).toEqual({ from: 4, typed: "re" });
  expect(refAt("me@home.org", 11)).toBeUndefined();
  expect(refAt("see @re and", 11)).toBeUndefined();
  expect(refAt("see @readme", 7)).toBeUndefined();
});
