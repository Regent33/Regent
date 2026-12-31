// The board, the agents who work on it, and several of them at once. Split from
// `core.ts` (file-size rule).
import type { CommandSpec } from "@app/config/commandSpec.ts";

export const BOARD_COMMANDS: readonly CommandSpec[] = [
  {
    name: "kanban",
    group: "board",
    summary: "a board of tasks for you and your agents",
    needsDeacon: true,
    subcommands: [
      ["list [column]", "every task: todo, in_progress, in_review, blocked, done, archived"],
      ["create <title>", "a new task, for an agent with --agent <name>"],
      [
        "show <id>",
        "what is being done on it now, and the result (an id can be its start, or the title)",
      ],
      ['edit <id> ["<title>"]', "a new title, and new details with --details"],
      ["assign <id> <agent>", "give a waiting task to an agent"],
      ["start <id>", "its agent does it now, and you see the steps"],
      ['tell <id> "<words>"', "say something to its agent while it works"],
      ["stop <id>", "end the work on it"],
      ["accept <id>", "the result is good: done"],
      ['back <id> "<words>"', "not yet: its agent does it again, and remembers why"],
      ["review|block|unblock|complete <id>", "move a task yourself"],
      ["archive|unarchive <id> [<id> …]", "put tasks away with their results, or back"],
      ["remove <id> [<id> …]", "take tasks off the board, for good"],
      ["clear", 'take every task off, after you typed "delete all"'],
    ],
    flags: [
      { name: "agent", alias: "a", type: "string", doc: "create: the agent who does it" },
      { name: "details", alias: "d", type: "string", doc: "create, edit: more about the task" },
      { name: "yes", type: "boolean", doc: "clear: don't ask, for scripts" },
      { name: "json", type: "boolean", doc: "list, show: one JSON document instead of prose" },
    ],
    examples: [
      "regent kanban list",
      'regent kanban create "Translate the menu" --agent cook',
      'regent kanban back task_12 "keep the French names"',
    ],
    seeAlso: ["agents"],
  },
  {
    name: "agents",
    group: "board",
    summary: "your agents: each does tasks by its own instructions and remembers its own work",
    needsDeacon: true,
    usage: [
      "regent agents [list]",
      'regent agents create|edit <name> [-d "..."] [--prompt "..."] [-m <model>] [-t <tools>]',
      "regent agents show|remove <name>",
      "regent agents picture <name> <file | remove>",
      'regent agents task <name> "<what to do>"  (does it now, and shows the result)',
      'regent agents memory <name> [add "<note>" | keep <number> | forget <number|all>]',
      "regent agents auto [on|off]  (take tasks from the board by themselves)",
    ],
    flags: [
      { name: "description", alias: "d", type: "string", doc: "what the agent is for" },
      { name: "prompt", type: "string", doc: "its system prompt" },
      { name: "model", alias: "m", type: "string", doc: "model to run it on" },
      { name: "tools", alias: "t", type: "string", doc: "comma-separated tool allowlist" },
      { name: "learns", type: "string", doc: "on | off: takes notes in its tasks" },
      { name: "reads-owner", type: "string", doc: "on | off: reads what Regent knows about you" },
      { name: "json", type: "boolean", doc: "list, show: one JSON document instead of prose" },
    ],
    examples: [
      'regent agents create reviewer -d "reviews PRs" -m claude-opus-5-6',
      'regent agents task reviewer "Check the last commit"',
    ],
    seeAlso: ["swarm", "mom", "kanban"],
  },
  {
    name: "swarm",
    group: "board",
    summary: "several agents on one request: on or off, and how many",
    needsDeacon: true,
    usage: ["regent swarm [on|off] [<number of agents, 2 to 20>]", "regent swarm status"],
    examples: ["regent swarm on 6", "regent swarm off"],
    seeAlso: ["agents", "model"],
  },
  {
    name: "mom",
    group: "board",
    summary: "several models answer, and one makes the best of it",
    usage: [
      "regent mom list",
      "regent mom create <name> --proposers a,b --aggregator c",
      'regent mom run <name> "<brief>"',
    ],
    flags: [
      { name: "proposers", alias: "p", type: "string", doc: "comma-separated proposer models" },
      { name: "aggregator", alias: "a", type: "string", doc: "model that merges the proposals" },
      { name: "max", type: "string", doc: "cap on proposers actually run" },
    ],
    examples: ['regent mom run research "compare these two designs"'],
  },
];
