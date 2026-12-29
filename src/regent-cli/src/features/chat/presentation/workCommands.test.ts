import { expect, test } from "bun:test";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import type { ChatPort, TurnChange } from "@features/chat/domain/chatPort.ts";
import { initialChatState } from "@features/chat/domain/transcript.ts";
import { type ChatCommandContext, runCommand } from "@features/chat/presentation/chatCommands.ts";
import { ok } from "@shared/kernel/result.ts";

function chat(port: Partial<ChatPort> = {}, phase: "idle" | "busy" = "idle", cwd = "/nowhere") {
  const notes: string[] = [];
  const sent: string[] = [];
  let look = { focus: false, times: false };
  let folder = cwd;
  const context = () =>
    ({
      port,
      state: { ...initialChatState, phase, contextTokens: 50, maxContextTokens: 200 },
      cwd: folder,
      home: "/nowhere",
      look,
      note: (text: string) => notes.push(text),
      deliver: (text: string) => sent.push(text),
      setLook: (next: typeof look) => {
        look = next;
      },
      moveTo: (next: string) => {
        folder = next;
      },
    }) as unknown as ChatCommandContext;
  /** Types a command and waits for its next note or message. */
  const type = async (line: string) => {
    const before = notes.length + sent.length;
    runCommand(line, context());
    for (let i = 0; i < 400 && notes.length + sent.length === before; i++) await Bun.sleep(25);
    return notes.at(-1) ?? "";
  };
  return { type, notes, sent, look: () => look, folder: () => folder };
}

test("steer reaches the running turn, and is sent as usual when none runs", async () => {
  const told: string[] = [];
  const hears = (heard: boolean) => ({
    steer: async (text: string) => {
      told.push(text);
      return ok({ heard });
    },
  });
  const busy = chat(hears(true), "busy");
  expect(await busy.type("steer use the French file")).toContain('"use the French file"');
  expect(busy.sent).toEqual([]);

  const justEnded = chat(hears(false), "busy");
  await justEnded.type("steer and the tests");
  expect(justEnded.sent).toEqual(["and the tests"]);

  const idle = chat(hears(true));
  await idle.type("steer hello");
  expect(idle.sent).toEqual(["hello"]);
  expect(told).toEqual(["use the French file", "and the tests"]);
  expect(await idle.type("steer")).toStartWith("usage:");
});

test("subgoal adds to the running goal, and is never sent as a message", async () => {
  const told: unknown[] = [];
  const hears = (heard: boolean) => ({
    steer: async (text: string, toGoal?: boolean) => {
      told.push([text, toGoal]);
      return ok({ heard });
    },
  });
  const working = chat(hears(true), "busy");
  expect(await working.type("subgoal the docs too")).toContain('"the docs too"');
  const none = chat(hears(false));
  expect(await none.type("subgoal the docs too")).toContain("no goal is running");
  expect(told).toEqual([
    ["the docs too", true],
    ["the docs too", true],
  ]);
  expect([...working.sent, ...none.sent]).toEqual([]);
  expect(await none.type("subgoal")).toStartWith("usage: /subgoal");
});

test("goal, plan and review travel to the engine; a goal needs words", async () => {
  const c = chat();
  for (const line of ["goal all tests pass", "plan move the page", "review"]) await c.type(line);
  expect(c.sent).toEqual(["/goal all tests pass", "/plan move the page", "/review"]);
  expect(await c.type("goal")).toStartWith("usage: /goal");
});

test("rollback shows the files first and changes them only on yes", async () => {
  const applied: boolean[] = [];
  let changes: TurnChange[] = [{ path: "a.txt", change: "modified" }];
  const port = {
    rollback: async (apply: boolean) => {
      applied.push(apply);
      return ok({ changes });
    },
  };
  const c = chat(port);
  expect(await c.type("rollback")).toContain("modified a.txt");
  expect(applied).toEqual([false]);
  expect(await c.type("rollback yes")).toStartWith("↶ put back");
  expect(applied).toEqual([false, true]);
  expect(await c.type("rollback everything")).toStartWith("usage:");
  changes = [];
  expect(await c.type("rollback")).toContain("no file changes");
  expect(await chat(port, "busy").type("rollback yes")).toContain("/stop it first");
  expect(applied).toHaveLength(3);
});

test("branch says how to open the copy", async () => {
  const c = chat({ branch: async () => ok({ session_id: "sess_2", title: "Trip (branch)" }) });
  const note = await c.type("branch");
  expect(note).toContain('"Trip (branch)"');
  expect(note).toContain("regent sessions resume sess_2");
});

test("context still says how full the chat is when the breakdown can't be had", async () => {
  const failed = { ok: false as const, error: { kind: "rpc" as const, message: "no" } };
  const c = chat({ contextBudget: async () => failed });
  expect(await c.type("context")).toStartWith("This chat fills 50 of 200 tokens (25%).\n██");
});

test("focus and timestamps are switches, each its own", async () => {
  const c = chat();
  await c.type("focus");
  await c.type("timestamps");
  expect(c.look()).toEqual({ focus: true, times: true });
  await c.type("focus");
  expect(c.look()).toEqual({ focus: false, times: true });
});

test("worktree makes a folder on its own branch, goes back, and finds it again", async () => {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), "regent-worktree-")));
  const repo = join(root, "shop");
  const git = (...args: string[]) => execFileSync("git", ["-C", repo, ...args], { stdio: "pipe" });
  try {
    execFileSync("git", ["init", "-q", repo], { stdio: "pipe" });
    writeFileSync(join(repo, "a.txt"), "a");
    git("add", ".");
    git("-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-qm", "first");
    const moves: string[] = [];
    const port = {
      workIn: async (folder: string) => {
        moves.push(basename(folder));
        return ok({ root: folder });
      },
    };
    const c = chat(port, "idle", repo);
    expect(await c.type("worktree try-red")).toContain("on branch try-red");
    expect(basename(c.folder())).toBe("shop-try-red");
    expect(existsSync(join(c.folder(), "a.txt"))).toBe(true);
    expect(git("branch", "--list", "try-red").toString()).toContain("try-red");
    expect(await c.type("worktree main")).toStartWith("⌂ back in");
    expect(basename(c.folder())).toBe("shop");
    // From one work folder to the next: both sit beside the repository.
    await c.type("worktree try-red");
    await c.type("worktree try-blue");
    expect(dirname(c.folder())).toBe(dirname(join(root, "x")));
    expect(moves).toEqual(["shop-try-red", "shop", "shop-try-red", "shop-try-blue"]);
    expect(await c.type("worktree ../x")).toContain("a name takes");
    expect(await c.type("worktree --force")).toContain("a name takes");
    expect(await c.type("worktree")).toContain("shop-try-blue");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}, 30_000);

test("worktree outside a repository says why", async () => {
  const dir = mkdtempSync(join(tmpdir(), "regent-no-repo-"));
  try {
    const c = chat({}, "idle", dir);
    expect(await c.type("worktree x")).toStartWith("⚠ /worktree:");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
