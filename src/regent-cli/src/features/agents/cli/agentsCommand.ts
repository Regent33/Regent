// `regent agents …` — the App's Agents: persistent definitions (name · role ·
// instructions · optional model/tools) that do tasks from the board and keep
// their own notes. The deacon owns the store; the CLI talks agents.* over RPC.
import { parseFlags } from "@app/cli/args.ts";
import { out, printError, printJson } from "@app/cli/runtime.ts";
import { agentMemoryCommand } from "@features/agents/cli/agentMemory.ts";
import { agentsListLines } from "@features/agents/cli/agentsList.ts";
import { type Agent, autoCommand, showAgent, taskCommand } from "@features/agents/cli/agentWork.ts";
import { pictureCommand } from "@features/persona/cli/picture.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const FLAGS = {
  description: { type: "string", alias: "d" },
  prompt: { type: "string" },
  model: { type: "string", alias: "m" },
  tools: { type: "string", alias: "t" },
  learns: { type: "string" },
  "reads-owner": { type: "string" },
} as const;

const USAGE =
  'usage: regent agents [list | create <name> --description "..." --prompt "..." [--model m] [--tools a,b] | show <name> | edit <name> [flags] | remove <name> | picture <name> <file | remove> | task <name> "<what to do>" | memory <name> [add|keep|forget …] | auto [on|off]]';

export async function agentsCommand(client: IRpcClient, args: string[]): Promise<number> {
  const json = args.includes("--json");
  const [sub = "list", ...rest] = args.filter((a) => a !== "--json");
  switch (sub) {
    case "list":
      return list(client, json);
    case "create":
    case "add":
      return create(client, rest);
    case "edit":
      return edit(client, rest);
    case "show":
      return showAgent(client, rest[0], json);
    case "remove":
    case "rm":
    case "delete":
      return remove(client, rest[0]);
    case "picture":
      return pictureCommand(client, "agent", rest);
    case "task":
      return taskCommand(client, rest);
    case "memory":
    case "notes":
      return agentMemoryCommand(client, rest);
    case "auto":
      return autoCommand(client, rest);
    default:
      printError(`unknown agents subcommand: ${sub}`);
      out(USAGE);
      return 1;
  }
}

async function list(client: IRpcClient, json: boolean): Promise<number> {
  const res = await client.call<Agent[]>("agents.list", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (json) return printJson(res.value);
  if (res.value.length === 0) {
    out(
      style.grey('no agents yet: regent agents create <name> --description "..." --prompt "..."'),
    );
    return 0;
  }
  // What an agent with no model of its own runs on. Best effort: a failed
  // lookup still prints "(inherits the main model)", never a bare dash.
  const model = await client.call<{ model?: string }>("model.get", {}, 10_000);
  const current = model.ok ? model.value.model : undefined;
  for (const line of agentsListLines(res.value, current)) out(line);
  return 0;
}

async function create(client: IRpcClient, rest: string[]): Promise<number> {
  const { values, positionals } = parseFlags(rest, FLAGS);
  const name = positionals[0];
  if (!name) {
    printError('usage: regent agents create <name> --description "..." --prompt "..."');
    return 1;
  }
  const exists = await client.call<Agent>("agents.show", { name }, 15_000);
  if (exists.ok) {
    printError(`agent '${name}' already exists: use \`regent agents edit ${name}\``);
    return 1;
  }
  const switches = readSwitches(values);
  if (!switches) return 1;
  return setAgent(client, {
    ...switches,
    name,
    description: str(values.description),
    system_prompt: str(values.prompt),
    model: str(values.model),
    tools: str(values.tools),
  });
}

async function edit(client: IRpcClient, rest: string[]): Promise<number> {
  const { values, positionals } = parseFlags(rest, FLAGS);
  const name = positionals[0];
  if (!name) {
    printError(
      "usage: regent agents edit <name> [--description ...] [--prompt ...] [--model ...] [--tools ...]",
    );
    return 1;
  }
  const cur = await client.call<Agent>("agents.show", { name }, 15_000);
  if (!cur.ok) {
    printError(cur.error.message);
    return 1;
  }
  const c = cur.value;
  // Bare `edit <name>` in a terminal → the field-by-field editor (flags-only
  // edit used to silently re-save unchanged values). Flags stay scriptable.
  const anyFlag =
    values.description !== undefined ||
    values.prompt !== undefined ||
    values.model !== undefined ||
    values.tools !== undefined ||
    values.learns !== undefined ||
    values["reads-owner"] !== undefined;
  if (!anyFlag) {
    if (!process.stdin.isTTY) {
      printError(
        "nothing to change. Pass at least one of --description/--prompt/--model/--tools/--learns/--reads-owner (interactive editor needs a terminal)",
      );
      return 1;
    }
    const { editInteractive } = await import("./agentsEditInteractive.ts");
    return editInteractive(client, {
      name,
      description: c.description,
      system_prompt: c.system_prompt,
      model: c.model ?? "",
      tools: c.tools ?? "",
    });
  }
  const switches = readSwitches(values);
  if (!switches) return 1;
  // Merge: a flag overrides; everything else keeps its current value.
  return setAgent(client, {
    ...switches,
    name,
    description: values.description !== undefined ? str(values.description) : c.description,
    system_prompt: values.prompt !== undefined ? str(values.prompt) : c.system_prompt,
    model: values.model !== undefined ? str(values.model) : (c.model ?? ""),
    tools: values.tools !== undefined ? str(values.tools) : (c.tools ?? ""),
  });
}

async function setAgent(
  client: IRpcClient,
  params: {
    name: string;
    description: string;
    system_prompt: string;
    model: string;
    tools: string;
    learns?: boolean;
    reads_owner?: boolean;
  },
): Promise<number> {
  const res = await client.call<{ ok: boolean }>("agents.set", params, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  out(`${style.pass("✓")} agent ${style.value(params.name)} saved`);
  return 0;
}

async function remove(client: IRpcClient, name: string | undefined): Promise<number> {
  if (!name) {
    printError("usage: regent agents remove <name>");
    return 1;
  }
  const res = await client.call<{ removed: boolean }>("agents.remove", { name }, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  if (!res.value.removed) {
    printError(`no agent '${name}'`);
    return 1;
  }
  out(`${style.pass("✓")} removed ${name}`);
  return 0;
}

/** `--learns on|off` and `--reads-owner on|off`; one that isn't given stays. */
function readSwitches(
  values: Record<string, string | boolean | undefined>,
): { learns?: boolean; reads_owner?: boolean } | undefined {
  const switches: Record<string, boolean> = {};
  for (const [flag, key] of [
    ["learns", "learns"],
    ["reads-owner", "reads_owner"],
  ] as const) {
    const word = values[flag];
    if (word === undefined) continue;
    if (word !== "on" && word !== "off") {
      printError(`--${flag} takes on or off`);
      return undefined;
    }
    switches[key] = word === "on";
  }
  return switches;
}

const str = (v: string | boolean | undefined): string => (typeof v === "string" ? v : "");
