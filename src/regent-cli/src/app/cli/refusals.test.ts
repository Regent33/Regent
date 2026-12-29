// What a mistyped id, name or number gets back. Each of these used to exit 0
// (or, for `mcp rename`, fail without a word), so a script carried on as if the
// change had been made. Live, 2026-12-23.
import { expect, spyOn, test } from "bun:test";
import { agentsCommand } from "@features/agents/cli/agentsCommand.ts";
import { cronCommand } from "@features/cron/cli/cronCommand.ts";
import { skillsCommand } from "@features/inspect/cli/inspectCommands.ts";
import { kanbanCommand } from "@features/kanban/cli/kanbanCommand.ts";
import { memoryCommand } from "@features/memory/cli/memoryCommand.ts";
import { keyAction } from "@features/persona/cli/personaActions.ts";
import { sessionsCommand } from "@features/sessions/cli/sessionsCommand.ts";
import { toolsCommand } from "@features/tools/cli/toolsCommand.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";

type Command = (client: IRpcClient, args: string[]) => Promise<number>;

/** Run it against a deacon that answers every call with `value`. */
async function against(value: unknown, command: Command, args: string[]) {
  const out = spyOn(process.stdout, "write").mockImplementation(() => true);
  const err = spyOn(process.stderr, "write").mockImplementation(() => true);
  const calls: string[] = [];
  const call = async (method: string) => {
    calls.push(method);
    return { ok: true, value };
  };
  try {
    const code = await command({ call } as unknown as IRpcClient, args);
    const text = (s: typeof out) => s.mock.calls.map((c) => String(c[0])).join("");
    return { code, calls, out: text(out), err: text(err) };
  } finally {
    out.mockRestore();
    err.mockRestore();
  }
}

const NOTHING_FOUND = {
  approved: false,
  node_id: null,
  removed: false,
  found: false,
  forgotten: false,
  queued: false,
  updated: false,
};

test("an id that matches nothing is a failure, said on stderr", async () => {
  const runs: Array<[Command, string[]]> = [
    ...["approve", "reject", "pin", "unpin", "forget"].map((verb): [Command, string[]] => [
      memoryCommand,
      [verb, "nope"],
    ]),
    ...["remove", "pause", "resume", "run"].map((verb): [Command, string[]] => [
      cronCommand,
      [verb, "nope"],
    ]),
    [cronCommand, ["edit", "nope", "--name", "x"]],
    [agentsCommand, ["remove", "nope"]],
  ];
  for (const [command, args] of runs) {
    const r = await against(NOTHING_FOUND, command, args);
    expect([args, r.code, r.out]).toEqual([args, 1, ""]);
    expect(r.err).toMatch(/no |nothing /);
  }
});

test("a mistyped limit, column or verb is refused before anything is asked", async () => {
  const soul: Command = (client, args) => keyAction(client, "soul", "soul", args);
  const runs: Array<[Command, string[]]> = [
    [sessionsCommand, ["list", "--limit", "abc"]],
    [sessionsCommand, ["list", "--limit", "-3"]],
    [sessionsCommand, ["list", "--limt", "3"]],
    [kanbanCommand, ["list", "nostatus"]],
    [cronCommand, ["autostart", "--stauts"]],
    [soul, ["bogus"]],
  ];
  for (const [command, args] of runs) {
    const r = await against([], command, args);
    expect([args, r.code !== 0, r.calls]).toEqual([args, true, []]);
  }
});

test("cron add takes the name the way help shows it", async () => {
  const args = ["add", "--name=standup", "--schedule=1d", "--prompt=hi"];
  expect((await against({ id: "job_1" }, cronCommand, args)).code).toBe(0);
});

test("the board lists whole task ids, because every other verb needs one", async () => {
  const id = "task_460020de9d3f4b1a8f5c2e7d6b1a0c9e";
  const task = { id, board: "default", title: "t", status: "todo", assignee: null };
  expect((await against([task], kanbanCommand, ["list"])).out).toContain(id);
});

// Nobody types 36 letters: cron and the board took nothing else.
test("a job and a task go by their name, or the start of their id", async () => {
  const id = "job_460020de9d3f4b1a8f5c2e7d6b1a0c9e";
  const twin = "job_4600aaaa9d3f4b1a8f5c2e7d6b1a0c9e";
  const asked: unknown[] = [];
  const call = async (method: string, params: unknown) => {
    const list = [
      { id, name: "Standup", title: "Standup" },
      { id: twin, name: "News", title: "News" },
    ];
    if (method.endsWith(".list")) return { ok: true, value: list };
    asked.push([method, params]);
    return { ok: true, value: { found: true, removed: true, ok: true } };
  };
  const client = { call } as unknown as IRpcClient;
  const quiet = [
    spyOn(process.stdout, "write").mockImplementation(() => true),
    spyOn(process.stderr, "write").mockImplementation(() => true),
  ];
  try {
    expect(await cronCommand(client, ["pause", "standup"])).toBe(0);
    expect(await cronCommand(client, ["remove", "4600aa"])).toBe(0);
    expect(await kanbanCommand(client, ["accept", "job_460020"])).toBe(0);
    expect(await kanbanCommand(client, ["remove", "News", "460020"])).toBe(0);
    expect(asked).toEqual([
      ["cron.set_enabled", { id, enabled: false }],
      ["cron.remove", { id: twin }],
      ["kanban.accept", { id }],
      ["kanban.remove", { id: twin }],
      ["kanban.remove", { id }],
    ]);
    // Two can be meant: they are listed, and nothing is done.
    expect(await cronCommand(client, ["remove", "4600"])).toBe(1);
    expect(await kanbanCommand(client, ["remove", "4600"])).toBe(1);
    expect(asked).toHaveLength(5);
  } finally {
    for (const spy of quiet) spy.mockRestore();
  }
});

test("--json is one document on stdout, also when there is nothing", async () => {
  const runs: Array<[Command, string[]]> = [
    [agentsCommand, ["list", "--json"]],
    [cronCommand, ["list", "--json"]],
    [kanbanCommand, ["list", "--json"]],
    [memoryCommand, ["pending", "--json"]],
    [sessionsCommand, ["list", "--json"]],
    [skillsCommand, ["list", "--json"]],
    [(client, args) => toolsCommand(client, "", args), ["list", "--json"]],
  ];
  for (const [command, args] of runs) {
    const some = await against([{ name: "x", title: "x" }], command, args);
    expect([some.code, JSON.parse(some.out), some.err]).toEqual([
      0,
      [{ name: "x", title: "x" }],
      "",
    ]);
    expect(JSON.parse((await against([], command, args)).out)).toEqual([]);
  }
});
