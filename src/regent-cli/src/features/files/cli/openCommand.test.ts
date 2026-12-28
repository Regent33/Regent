import { afterAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type Launch, openCommand, openSteps } from "./openCommand.ts";

const root = mkdtempSync(join(tmpdir(), "regent-open-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));
writeFileSync(join(root, "plan one.pdf"), "x");
mkdirSync(join(root, "bin"));
writeFileSync(join(root, "bin", "setup.exe"), "x");

function run(args: string[]) {
  const launched: Launch[] = [];
  const lines: string[] = [];
  const code = openCommand(args, {
    launch: (step) => launched.push(step),
    say: (line) => lines.push(line),
    cwd: root,
    home: root,
    env: {},
  });
  return { code, launched, lines };
}

test("a document opens with its default app and is shown in its folder", () => {
  const { code, launched } = run(["plan", "one.pdf"]); // unquoted spaces rejoin
  expect(code).toBe(0);
  expect(launched).toEqual(openSteps(join(root, "plan one.pdf"), "open", process.platform));
  expect(launched).toHaveLength(2);
});

test("a program is only shown in its folder, never run", () => {
  const { code, launched, lines } = run(["bin/setup.exe"]);
  expect(code).toBe(0);
  expect(launched).toEqual(openSteps(join(root, "bin", "setup.exe"), "program", process.platform));
  expect(launched).toHaveLength(1);
  expect(lines.join("\n")).toContain("program");
});

test("a missing path or no path is an error, and nothing launches", () => {
  expect(run(["nope.pdf"])).toMatchObject({ code: 1, launched: [] });
  expect(run([])).toMatchObject({ code: 2, launched: [] });
});

test("each platform's way to open and to reveal", () => {
  expect(openSteps("C:\\a b\\x.pdf", "open", "win32")).toEqual([
    { command: "explorer.exe", args: ['"C:\\a b\\x.pdf"'], verbatim: true },
    { command: "explorer.exe", args: ['/select,"C:\\a b\\x.pdf"'], verbatim: true },
  ]);
  expect(openSteps("/u/x.pdf", "program", "darwin")).toEqual([
    { command: "open", args: ["-R", "/u/x.pdf"], verbatim: false },
  ]);
  expect(openSteps("/u/d/x.pdf", "open", "linux")).toEqual([
    { command: "xdg-open", args: ["/u/d/x.pdf"], verbatim: false },
    { command: "xdg-open", args: ["/u/d"], verbatim: false },
  ]);
});
