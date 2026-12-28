// Quote handling for in-chat commands: create-style commands carry quoted,
// space-containing arguments and must reach the CLI subprocess intact.
import { expect, test } from "bun:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { runChatCommand, tokenize } from "./runChatCommand.ts";

test("plain words split on whitespace", () => {
  expect(tokenize("kanban list")).toEqual(["kanban", "list"]);
});

test("double and single quotes group and strip", () => {
  expect(
    tokenize('agents create bob --description "senior rust reviewer" --prompt "be terse"'),
  ).toEqual([
    "agents",
    "create",
    "bob",
    "--description",
    "senior rust reviewer",
    "--prompt",
    "be terse",
  ]);
  expect(tokenize("mom run research 'compare rust web frameworks'")).toEqual([
    "mom",
    "run",
    "research",
    "compare rust web frameworks",
  ]);
});

test("empty quoted arg survives and unterminated quote takes the rest", () => {
  expect(tokenize('x --flag ""')).toEqual(["x", "--flag", ""]);
  expect(tokenize('x "unterminated tail')).toEqual(["x", "unterminated tail"]);
});

// The command runs as a process of its own that nobody can type into. A stand-in
// for the CLI that reads all of stdin first, as `ask` and `keys set` do.
test("a command that reads stdin answers at once, and edit commands are run", async () => {
  const dir = mkdtempSync(join(tmpdir(), "regent-chat-command-"));
  const cli = join(dir, "cli.ts");
  writeFileSync(cli, "await Bun.stdin.text(); console.log(process.argv.slice(2).join('|'));");
  const entry = process.argv[1] ?? "";
  process.argv[1] = cli;
  try {
    const say = (line: string) =>
      new Promise<string>((resolve) => runChatCommand(dir, line, resolve));
    expect(await say('ask "what is new"')).toBe("ask|what is new");
    expect(await say("cron edit job_1 --name x")).toBe("cron|edit|job_1|--name|x");
    expect(await say("kanban create edit the video")).toBe("kanban|create|edit|the|video");
    expect(await say("logs -f")).toContain("Run it in a terminal");
  } finally {
    process.argv[1] = entry;
  }
});
