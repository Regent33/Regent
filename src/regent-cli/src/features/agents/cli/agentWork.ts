// What an agent is, and having it work: `agents show`, `agents task`, and
// `agents auto`, whether they take tasks from the board by themselves.
import { onOff } from "@app/cli/onOff.ts";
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
export const autoCommand = (client: IRpcClient, args: string[]): Promise<number> =>
  onOff(
    client,
    {
      command: "regent agents auto",
      path: "board.enabled",
      title: "Agents take tasks from the board by themselves",
      on: "While Regent runs, they do every waiting task. That uses your model's tokens.",
      off: "They do only the tasks you start: regent kanban start <id>",
    },
    args,
  );
