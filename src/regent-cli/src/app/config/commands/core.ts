// Session, coding and model commands. Flags are transcribed from each
// command's own parseFlags spec; anything not listed there is not listed here.
import type { CommandSpec } from "@app/config/commandSpec.ts";
import { BOARD_COMMANDS } from "./board.ts";
import { IMPORT_COMMAND } from "./controls.ts";
import { MODEL_COMMANDS } from "./models.ts";

export const CORE_COMMANDS: readonly CommandSpec[] = [
  {
    name: "chat",
    group: "session",
    summary: "talk with Regent (the same as `regent` alone)",
    usage: ["regent", "regent chat [--continue]"],
    flags: [{ name: "continue", alias: "c", type: "boolean", doc: "go on with your last chat" }],
    examples: ["regent", "regent --continue"],
    seeAlso: ["sessions", "code"],
  },
  {
    name: "ask",
    group: "session",
    summary: "ask one question and get the answer, also in scripts",
    usage: [
      'regent ask "<question>"',
      "… | regent ask",
      '… | regent ask "<what to do with it>"',
      "regent ask -- <words that may begin with a dash>",
    ],
    flags: [
      { name: "continue", alias: "c", type: "boolean", doc: "continue the last session" },
      {
        name: "json",
        type: "boolean",
        doc: "one JSON object instead of prose; it says why it failed",
      },
      { name: "yes", type: "boolean", doc: "allow gated actions instead of denying them" },
      { name: "timeout", type: "string", doc: "give up after N seconds" },
      { name: "events", type: "boolean", doc: "NDJSON event stream on stdout (automation)" },
      { name: "session", type: "string", doc: "continue a specific session id (automation)" },
    ],
    exitCodes: [
      ["0", "answered, also when an action was denied"],
      ["1", "it failed: the AI provider or the engine said no"],
      ["2", "used wrongly: nothing was asked"],
      ["3", "stopped by --timeout"],
      ["4", "Regent's engine, or the chat to go on with, isn't there"],
      ["130", "stopped by somebody"],
    ],
    examples: [
      'regent ask "what changed in this repo today"',
      'echo "summarise this" | regent ask',
      'git diff | regent ask "review this"',
      'regent ask "list the open PRs" --json',
    ],
    seeAlso: ["chat", "code"],
  },
  {
    name: "sessions",
    group: "session",
    summary: "find and continue earlier chats",
    needsDeacon: true,
    subcommands: [
      ["list", "your chats, the newest first"],
      ["search <words>", "find a chat by what was said in it"],
      ["resume <chat>", "open one again: its id, the start of it, or its title"],
    ],
    flags: [
      { name: "limit", type: "string", doc: "how many to list" },
      { name: "all", type: "boolean", doc: "also Regent's own: reviews and background work" },
      { name: "json", type: "boolean", doc: "one JSON document instead of a table" },
    ],
    examples: ["regent sessions list --limit 50", "regent sessions resume sess_529a8d14"],
  },
  {
    name: "memory",
    group: "session",
    summary: "what Regent remembers: read it, approve it, forget it",
    needsDeacon: true,
    subcommands: [
      ["pending", "memories waiting for review"],
      ["approve <id>", "keep a pending memory"],
      ["reject <id>", "discard a pending memory"],
      ["list", "everything remembered"],
      ["pin <id>", "keep a memory from ever being pruned"],
      ["unpin <id>", "undo a pin"],
      ["forget <id>", "delete a memory"],
    ],
    flags: [
      { name: "json", type: "boolean", doc: "pending, list: one JSON document instead of prose" },
    ],
    examples: ["regent memory pending", "regent memory approve 12"],
  },
  {
    name: "library",
    group: "session",
    summary: "your second brain: files and links as linked pages",
    needsDeacon: true,
    subcommands: [
      ["add <file or link>", "shows the size and rough cost, asks, then has the model make pages"],
      ["list", "its folder, pages and sources"],
      ["show <page>", "print one page"],
      ["check", "finds broken links, lost sources and unlinked pages; changes nothing"],
    ],
    flags: [
      { name: "deep", type: "boolean", doc: "check: have the model find contradictions too" },
      { name: "yes", type: "boolean", doc: "add, or check --deep, without asking" },
    ],
    examples: [
      "regent library add notes.pdf",
      "regent library show Cebu",
      "regent library check --deep",
    ],
    seeAlso: ["memory"],
  },
  IMPORT_COMMAND,
  {
    name: "status",
    group: "session",
    summary: "the model and the scheduled jobs at a glance",
    needsDeacon: true,
    seeAlso: ["doctor"],
  },
  {
    name: "open",
    group: "session",
    summary: "open a file Regent made, or show it in its folder",
    usage: ["regent open <path>"],
    examples: ['regent open "~/.regent/artifacts/report/plan.pdf"'],
  },
  {
    name: "code",
    group: "coding",
    summary: "change code: a plan first, then the change, checked by your tests",
    usage: ['regent code "<task>"', "regent code settings [auto on|off]"],
    flags: [
      { name: "yes", alias: "y", type: "boolean", doc: "approve the plan without asking" },
      { name: "skill", type: "string", doc: "a skill to work by" },
      { name: "review", type: "string", doc: "a skill that checks the change; repeat for more" },
    ],
    examples: ['regent code "add a --json flag to doctor"', "regent code settings auto on"],
    seeAlso: ["auto"],
  },
  {
    name: "auto",
    group: "coding",
    summary: "let Regent work without asking first (on | off)",
    usage: ["regent auto [on|off]", "regent auto careful [on|off]"],
    examples: ["regent auto on", "regent auto careful on"],
    seeAlso: ["code", "security"],
  },
  ...BOARD_COMMANDS,
  ...MODEL_COMMANDS,
];
