// Commands that steer a piece of work: `/steer`, `/subgoal`, `/branch`,
// `/rollback`, `/worktree`, `/context` and `/usage`. Each talks to the engine through the chat's port.

import { basename, dirname, join, resolve } from "node:path";
import { git } from "@features/chat/data/refs.ts";
import type { TurnChange } from "@features/chat/domain/chatPort.ts";
import { contextReport } from "@features/chat/domain/contextUse.ts";
import { preview } from "@features/chat/domain/history.ts";
import type { ChatCommandContext } from "@features/chat/presentation/chatCommands.ts";
import { usageReport } from "@features/insights/domain/usageReport.ts";

/** `/steer <text>`: into the running turn, or sent as usual when none is. */
export async function steer(c: ChatCommandContext, text: string): Promise<void> {
  if (!text) return c.note("usage: /steer <what Regent should know now>");
  if (c.state.phase === "idle") return c.deliver(text);
  const res = await c.port.steer(text);
  if (!res.ok) return c.note(`⚠ /steer: ${res.error.message}`);
  // The turn ended while this was on its way: it still has to be said.
  if (!res.value.heard) return c.deliver(text);
  c.note(`↪ told Regent, which reads it before its next step: "${preview(text)}"`);
}

/** `/subgoal <text>`: one more thing the running goal needs. */
export async function subgoal(c: ChatCommandContext, text: string): Promise<void> {
  if (!text) return c.note("usage: /subgoal <what else should be true when it's done>");
  const res = await c.port.steer(text, true);
  if (!res.ok) return c.note(`⚠ /subgoal: ${res.error.message}`);
  if (!res.value.heard) return c.note(`no goal is running; start one with /goal ${preview(text)}`);
  c.note(`◎ added to the goal, and checked before Regent stops: "${preview(text)}"`);
}

/** `/branch`: a copy of this chat to try something else in. */
export async function branch(c: ChatCommandContext): Promise<void> {
  const res = await c.port.branch();
  if (!res.ok) return c.note(`⚠ /branch: ${res.error.message}`);
  const { session_id, title } = res.value;
  const running = c.state.phase === "idle" ? "" : " (without the turn that is still running)";
  c.note(
    `⑂ copied this chat${running}${title ? ` as "${title}"` : ""}. You are still in the first one.\n` +
      `  Open the copy in another terminal: regent sessions resume ${session_id}`,
  );
}

const list = (changes: readonly TurnChange[]) =>
  changes.map((f) => `  ${f.change.padEnd(8)} ${f.path}`).join("\n");

/** `/rollback` lists the files the last turn changed; `/rollback yes` puts
 * them back. Again goes back one more turn. */
export async function rollback(c: ChatCommandContext, arg: string): Promise<void> {
  if (c.state.phase !== "idle") return c.note("a turn is running; /stop it first");
  const apply = /^y(es)?$/i.test(arg);
  if (arg && !apply) return c.note("usage: /rollback to look, /rollback yes to put the files back");
  const res = await c.port.rollback(apply);
  if (!res.ok) return c.note(`⚠ /rollback: ${res.error.message}`);
  const { changes } = res.value;
  if (changes.length === 0) return c.note("no file changes from this chat to put back");
  if (apply) {
    return c.note(`↶ put back as they were:\n${list(changes)}\nRegent still remembers the turn.`);
  }
  c.note(
    `Regent last changed these files:\n${list(changes)}\n` +
      "/rollback yes puts them back and deletes the created ones, along with any edits you made " +
      "to them since. What its terminal commands changed isn't covered, only files they deleted by name.",
  );
}

/** `/context`: how full this chat is, and what fills it. */
export async function context(c: ChatCommandContext): Promise<void> {
  const res = await c.port.contextBudget();
  const { contextTokens, maxContextTokens } = c.state;
  c.note(contextReport(contextTokens, maxContextTokens, res.ok ? res.value : null));
}

/** `/usage`: what this chat, today and the last week used, and the price. */
export async function usage(c: ChatCommandContext): Promise<void> {
  const res = await c.port.usage();
  c.note(res.ok ? usageReport(res.value) : `⚠ /usage: ${res.error.message}`);
}

const NAME = /^[A-Za-z0-9][\w.-]{0,60}$/;

/** `/worktree`: this repository's work folders. `/worktree <name>`: goes on in
 * its own folder beside the repository, on a branch of that name, so nothing
 * here changes. `/worktree main`: back to the repository itself. */
export async function worktree(c: ChatCommandContext, name: string): Promise<void> {
  try {
    if (!name) {
      const folders = await git(c.cwd, ["worktree", "list"]);
      return c.note(`${folders}\n\n/worktree <name> works in a folder of its own`);
    }
    if (c.state.phase !== "idle") return c.note("a turn is running; /stop it first");
    if (!NAME.test(name)) return c.note("a name takes letters, digits, dots and dashes");
    // The repository itself, also when this chat already moved: the folder
    // that holds the one shared `.git`.
    const shared = await git(c.cwd, ["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    const repo = dirname(shared);
    let folder = repo;
    if (name !== "main") {
      folder = join(dirname(repo), `${basename(repo)}-${name}`);
      const known = await git(repo, ["worktree", "list", "--porcelain"]);
      const exists = known.split("\n").some((line) => sameFolder(line, folder));
      if (!exists) {
        const taken = (await git(repo, ["branch", "--list", name])) !== "(nothing)";
        const on = taken ? [folder, name] : ["-b", name, folder];
        await git(c.cwd, ["worktree", "add", ...on]);
      }
    }
    const moved = await c.port.workIn(folder);
    if (!moved.ok) return c.note(`⚠ /worktree: ${moved.error.message}`);
    c.moveTo(folder);
    c.note(
      name === "main"
        ? `⌂ back in ${folder}`
        : `⌥ now working in ${folder}, on branch ${name}. /worktree main goes back.`,
    );
  } catch (e) {
    const why = (e instanceof Error ? e.message : String(e)).trim().split("\n").pop();
    c.note(`⚠ /worktree: ${why}`);
  }
}

function sameFolder(line: string, folder: string): boolean {
  if (!line.startsWith("worktree ")) return false;
  const at = resolve(line.slice("worktree ".length));
  return process.platform === "win32"
    ? at.toLowerCase() === resolve(folder).toLowerCase()
    : at === resolve(folder);
}
