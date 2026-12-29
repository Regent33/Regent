// What an agent is, and having it work: `agents show`, `agents task`, and
// `agents auto`, whether they take tasks from the board by themselves.
import { out, printError, printJson } from "@app/cli/runtime.ts";
import { putOnBoard } from "@features/kanban/cli/kanbanCommand.ts";
import { startCard } from "@features/kanban/cli/runCard.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

export interface Agent {
  name: string;
  description: string;
  system_prompt: string;
  model: string | null;
  tools: string | null;
  /** Takes notes in its tasks. */
  learns?: boolean;
  /** Reads what Regent knows about the owner. */
  reads_owner?: boolean;
  created_at: number;
  updated_at: number;
}

export async function showAgent(
  client: IRpcClient,
  name: string | undefined,
  json = false,
): Promise<number> {
  if (!name) {
    printError("usage: regent agents show <name>");
    return 1;
  }
  const res = await client.call<Agent>("agents.show", { name }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  const a = res.value;
  out(style.heading(a.name));
  out(`  ${style.grey("role   ")} ${a.description || "-"}`);
  out(`  ${style.grey("model  ")} ${a.model ?? style.grey("(inherits session model)")}`);
  out(`  ${style.grey("tools  ")} ${a.tools ?? style.grey("(full catalog)")}`);
  const learns = a.learns === false ? "takes no notes" : "takes notes in its tasks";
  const reads = a.reads_owner ? "reads what Regent knows about you" : "knows nothing about you";
  out(`  ${style.grey("memory ")} ${learns}, ${reads} ${style.grey(`(agents memory ${a.name})`)}`);
  // Multi-line prompts render as an indented block, not one squashed line.
  if (a.system_prompt) {
    out(`  ${style.grey("prompt ")}`);
    for (const line of a.system_prompt.split("\n")) out(`    ${line}`);
  } else {
    out(`  ${style.grey("prompt ")} ${style.grey("(none)")}`);
  }
  return 0;
}

/** Gives an agent a task and stays with it until the result is there. */
export async function taskCommand(client: IRpcClient, args: string[]): Promise<number> {
  const [agent, ...words] = args;
  const what = words.join(" ").trim();
  if (!agent || !what) {
    printError('usage: regent agents task <name> "<what to do>"');
    return 1;
  }
  // The first line names the card; the rest says more about it.
  const [title = "", ...more] = what.split("\n");
  const id = await putOnBoard(client, { title, agent, body: more.join("\n").trim() });
  if (id === undefined) return 1;
  out(`${style.pass("✓")} ${agent} has it: ${style.value(title)} ${style.grey(`(${id})`)}`);
  return startCard(client, id);
}

/** `agents auto on|off`: whether agents take waiting tasks without a start. */
export async function autoCommand(client: IRpcClient, args: string[]): Promise<number> {
  const word = (args[0] ?? "status").toLowerCase();
  if (args.length > 1 || !["on", "off", "status"].includes(word)) {
    printError("usage: regent agents auto [on|off|status]");
    return 1;
  }
  if (word !== "status") {
    const change = { path: "board.enabled", value: word === "on" };
    const set = await client.call("config.set", change, 30_000);
    if (!set.ok) {
      printError(set.error.message);
      return 1;
    }
  }
  const read = await client.call<{ board?: { enabled?: boolean } }>("config.get", {}, 30_000);
  if (!read.ok) {
    printError(read.error.message);
    return 1;
  }
  const on = read.value.board?.enabled === true;
  out(`Agents take tasks from the board by themselves: ${on ? "on" : "off"}`);
  out(
    style.grey(
      on
        ? "While Regent runs, they do every waiting task. That uses your model's tokens."
        : "They do only the tasks you start: regent kanban start <id>",
    ),
  );
  return 0;
}
