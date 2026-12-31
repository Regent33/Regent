// `regent kanban …` — the shared work board (kanban.* on the "default" board).
// The status verbs cover the full column flow (todo → in_progress → in_review →
// done, with blocked reachable from anywhere); `start`, `tell`, `stop`, `accept`
// and `back` are for the tasks your agents do.
import { parseFlags } from "@app/cli/args.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import { paintStatus, type Task } from "@features/kanban/domain/task.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { inTerminal } from "@shared/utils/inTerminal.ts";
import { editTask } from "./editTask.ts";
import { listTasks, taskIds } from "./listTasks.ts";
import { clearBoard, removeTasks } from "./removeTasks.ts";
import { followCard, startCard, terminal } from "./runCard.ts";
import { tell } from "./tellAgent.ts";

const USAGE =
  'usage: regent kanban [list [status] | create <title> [--agent <name>] [--details "..."] | show <id> | edit <id> ["<new title>"] [--details "..."] | assign <id> <agent> | start|stop|accept <id> | tell <id> "<words>" | archive|unarchive <id>… | remove <id>… | clear | back <id> "<what should be different>" | review|block|unblock|complete <id>]';

/** The words that any number of tasks may follow. */
const SEVERAL = ["remove", "rm", "delete", "archive", "unarchive"];
/** The words that no task follows. */
const NO_TASK = ["list", "create", "add", "clear"];

export async function kanbanCommand(client: IRpcClient, args: string[]): Promise<number> {
  const json = args.includes("--json");
  const [sub = "list", ...rest] = args.filter((a) => a !== "--json");
  if (rest[0] && !NO_TASK.includes(sub)) {
    const several = SEVERAL.includes(sub) ? rest.length : 1;
    const ids = await taskIds(client, rest.slice(0, several), sub === "unarchive");
    if (!ids) return 1;
    rest.splice(0, several, ...ids);
  }
  const id = rest[0];
  switch (sub) {
    case "list":
      return listTasks(client, id, json);
    case "create":
    case "add":
      return create(client, rest);
    case "show":
      return show(client, id, json);
    case "edit":
      return editTask(client, id, rest.slice(1));
    case "assign":
      return assign(client, id, rest[1]);
    case "start":
      return start(client, id);
    case "back":
      return back(client, id, rest.slice(1).join(" "));
    case "tell":
      return tell(client, id, rest.slice(1).join(" "));
    case "stop":
      return move(client, "stop", id, "stopping", "nothing is being done on it");
    case "accept":
      return move(client, "accept", id, "accepted", "there is no result waiting to be accepted");
    case "remove":
    case "rm":
    case "delete":
      return removeTasks(client, rest);
    case "archive":
    case "unarchive":
      return removeTasks(client, rest, sub);
    case "clear":
      return clearBoard(client, rest);
    case "review":
      return setStatus(client, id, "in_review", "in review", "review");
    case "block":
      return setStatus(client, id, "blocked", "blocked", "block");
    case "unblock":
      return setStatus(client, id, "todo", "unblocked", "unblock");
    case "complete":
    case "done":
      return setStatus(client, id, "done", "completed", "complete");
    default:
      printError(`unknown kanban subcommand: ${sub}`);
      out(USAGE);
      return 1;
  }
}

/** Puts a task on the board; returns its id, or says why it couldn't. */
export async function putOnBoard(
  client: IRpcClient,
  task: { title: string; agent?: string | undefined; body?: string | undefined },
): Promise<string | undefined> {
  const res = await client.call<{ id: string }>("kanban.create", task, 15_000);
  if (res.ok) return res.value.id;
  printError(res.error.message);
  return undefined;
}

const FLAGS = {
  agent: { type: "string", alias: "a" },
  details: { type: "string", alias: "d" },
} as const;

async function create(client: IRpcClient, rest: string[]): Promise<number> {
  const { values, positionals } = parseFlags(rest, FLAGS);
  const title = positionals.join(" ").trim();
  if (!title) {
    printError('usage: regent kanban create <title> [--agent <name>] [--details "..."]');
    return 1;
  }
  const { agent, details: body } = values as { agent?: string; details?: string };
  const id = await putOnBoard(client, { title, agent, body });
  if (id === undefined) return 1;
  out(`${style.pass("✓ created")} ${style.value(id)}`);
  if (agent) out(style.grey(`have ${agent} do it now: regent kanban start ${id}`));
  return 0;
}

async function show(client: IRpcClient, id: string | undefined, json: boolean): Promise<number> {
  if (!id) {
    printError("usage: regent kanban show <id>");
    return 1;
  }
  const res = await client.call<Task>("kanban.show", { id }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  const t = res.value;
  const row = (name: string, text: string | null | undefined) => {
    if (text) out(`  ${style.grey(name.padEnd(9))} ${text}`);
  };
  out(style.heading(t.title));
  row("id", t.id);
  row("status", paintStatus(t.status, t.status));
  row("agent", t.assignee ?? "-");
  row("details", t.description);
  row("doing now", t.running ? (t.activity ?? "starting") : undefined);
  row("sent back", t.feedback);
  row("problem", t.running ? undefined : inTerminal(t.error ?? ""));
  if (t.result) out(`\n${t.result}`);
  return 0;
}

/** Has its agent do it now. A task without one is yours: you started it. */
async function start(client: IRpcClient, id: string | undefined): Promise<number> {
  const card = id ? await client.call<Task>("kanban.show", { id }, 15_000) : undefined;
  if (card && !card.ok) {
    printError(card.error.message);
    return 1;
  }
  if (id && card?.value.assignee) return startCard(client, id);
  const code = await setStatus(client, id, "in_progress", "in progress", "start");
  if (code === 0)
    out(
      style.grey(
        `it is yours: no agent has it. To have one do it: regent kanban assign ${id} <agent>`,
      ),
    );
  return code;
}

/** Back to its agent with what should be different, which does it again. */
async function back(client: IRpcClient, id: string | undefined, words: string): Promise<number> {
  if (!id || !words.trim()) {
    printError('usage: regent kanban back <id> "<what should be different>"');
    return 1;
  }
  const res = await client.call<{ ok: boolean; remembered?: boolean; why?: string }>(
    "kanban.send_back",
    { id, words },
    15_000,
  );
  if (!res.ok || !res.value.ok) {
    printError(res.ok ? `${id} can't be sent back now` : res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} sent back`);
  if (res.value.remembered) out(style.grey("your words are kept in its memory for the next task"));
  else if (res.value.why) out(style.grey(`not kept in its memory: ${res.value.why}`));
  return followCard(client, id, terminal);
}

/** The steps that take a task and say whether it could be done. */
async function move(
  client: IRpcClient,
  verb: "stop" | "accept",
  id: string | undefined,
  done: string,
  why: string,
): Promise<number> {
  if (!id) {
    printError(`usage: regent kanban ${verb} <id>`);
    return 1;
  }
  const res = await client.call<{ ok: boolean }>(`kanban.${verb}`, { id }, 15_000);
  if (!res.ok || !res.value.ok) {
    printError(res.ok ? `${id}: ${why}` : res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} ${id} ${done}`);
  return 0;
}

async function assign(
  client: IRpcClient,
  id: string | undefined,
  worker: string | undefined,
): Promise<number> {
  if (!id || !worker) {
    printError("usage: regent kanban assign <id> <agent>");
    return 1;
  }
  const res = await client.call<{ claimed: boolean }>("kanban.assign", { id, worker }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (!res.value.claimed) {
    printError(`${id} can't be given to anybody now: only a waiting or blocked task can`);
    return 1;
  }
  out(
    `${style.pass("✓")} ${id} assigned to ${style.value(worker)} ${style.grey(`(have it done now: regent kanban start ${id})`)}`,
  );
  return 0;
}

async function setStatus(
  client: IRpcClient,
  id: string | undefined,
  status: string,
  verb: string,
  usage: string,
): Promise<number> {
  if (!id) {
    printError(`usage: regent kanban ${usage} <id>`);
    return 1;
  }
  const res = await client.call<{ ok: boolean }>("kanban.set_status", { id, status }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (!res.value.ok) {
    printError(`${id} can't be moved: there is no such task, or an agent works on it`);
    return 1;
  }
  out(`${style.pass("✓")} ${id} ${verb}`);
  return 0;
}
