import { expect, test } from "bun:test";
import { EXIT } from "@app/cli/exit.ts";
import { ownerHarness } from "@app/cli/ownerHarness.ts";
import type { Chat } from "@features/import/domain/chats.ts";
import { ok } from "@shared/kernel/result.ts";
import { importCommand } from "./importCommand.ts";

const day = (d: number): number => new Date(2026, 11, d, 12).getTime() / 1000;
const chat = (id: string, project: string | null, d: number, state: Chat["state"]): Chat => ({
  id,
  title: `Title ${id}`,
  project,
  started_at: day(d),
  used_at: day(d),
  bytes: 10,
  state,
});
const CHATS = [
  chat("a", "D:\\work\\site", 3, "new"),
  chat("b", "D:\\work\\site", 2, "copied"),
  chat("c", "/home/x/api", 1, "grown"),
  chat("d", null, 1, "continued"),
];
const COPIED = { added: 1, updated: 1, already: 0, continued: 0, skipped: [] };

const engine = (yes = false, skipped: { file: string; why: string }[] = []) =>
  ownerHarness(
    {
      "import.list": ok({ chats: CHATS, skipped, undo: 0 }),
      "import.start": ok({ ...COPIED, skipped }),
      "import.undo": ok({ removed: 2, kept: 1 }),
    },
    yes,
  );
const run = (h: ReturnType<typeof engine>, ...args: string[]) =>
  importCommand("default", args, h.io);

test("without a pick it shows the projects and copies nothing", async () => {
  const h = engine(true);
  expect(await run(h, "claude-code")).toBe(EXIT.ok);
  expect(h.calls.map(([method]) => method)).toEqual(["import.list"]);
  const text = h.lines.join("\n");
  expect(text).toContain("Claude Code: 4 chats, 2 not in Regent yet.");
  expect(text).toContain("D:\\work\\site");
  expect(text).toContain("no folder");
  expect(text).not.toContain("Title a");
});

test("--list names each chat, also of one project only", async () => {
  const h = engine();
  expect(await run(h, "codex", "--list", "--project", "api")).toBe(EXIT.ok);
  const text = h.lines.join("\n");
  expect(text).toContain("Title c");
  expect(text).not.toContain("Title a");
  expect(h.calls).toEqual([["import.list", { tool: "codex" }]]);
});

test("nothing is copied without a yes", async () => {
  const h = engine(false);
  expect(await run(h, "claude-code", "--all")).toBe(EXIT.failure);
  expect(h.prompts).toEqual(["Copy 2 chats from Claude Code into Regent?"]);
  expect(h.calls).toHaveLength(1);
  expect(h.errors[0]).toContain("--yes");
});

test("all, a project, a date and one chat each pick what isn't here yet", async () => {
  for (const [args, ids] of [
    [["--all"], ["a", "c"]],
    [["--project", "Site"], ["a"]],
    [["--since", "2026-12-02"], ["a"]],
    [["--chat", "c"], ["c"]],
  ] as const) {
    const h = engine();
    expect(await run(h, "claude-code", ...args, "--yes")).toBe(EXIT.ok);
    expect(h.calls[1]).toEqual(["import.start", { tool: "claude-code", ids }]);
    expect(h.lines[0]).toBe("Copied 1 chat. 1 chat had grown and got the new part.");
  }
});

test("a pick that is all here, or fits nothing, starts nothing", async () => {
  const here = engine(true);
  expect(await run(here, "codex", "--chat", "b")).toBe(EXIT.ok);
  expect(here.lines).toEqual(["Nothing new: 1 chat already in Regent."]);
  const none = engine(true);
  expect(await run(none, "codex", "--project", "nope")).toBe(EXIT.ok);
  expect(none.lines).toEqual(["No Codex chats found that fit."]);
  expect([...here.calls, ...none.calls].every(([m]) => m === "import.list")).toBe(true);
});

test("a file that was left out is named, without its hidden characters", async () => {
  const h = engine(false, [{ file: "x\u001b[2J.jsonl", why: "it is larger than 512 MB" }]);
  await run(h, "codex", "--all", "--yes");
  expect(h.lines.join("\n")).toContain("Left out x�[2J.jsonl: it is larger than 512 MB");
});

test("undo asks first and says what stayed", async () => {
  const no = engine(false);
  expect(await run(no, "codex", "--undo")).toBe(EXIT.failure);
  expect(no.calls).toEqual([]);
  const yes = engine(true);
  expect(await run(yes, "codex", "--undo")).toBe(EXIT.ok);
  expect(yes.calls).toEqual([["import.undo", { tool: "codex" }]]);
  expect(yes.lines[0]).toStartWith("Removed 2 chats. 1 chat you went on with stayed.");
});

test("a wrong word never reaches the engine", async () => {
  for (const args of [
    [],
    ["cursor"],
    ["codex", "extra"],
    ["codex", "--al"],
    ["codex", "--since", "yesterday"],
    ["codex", "--since", "2026-13-40"],
    ["codex", "--project"],
    ["codex", "--all", "--project", "site"],
    ["codex", "--undo", "--all"],
  ]) {
    const h = engine(true);
    expect([args, await run(h, ...args)]).toEqual([args, EXIT.usage]);
    expect(h.calls).toEqual([]);
  }
});
