// The CLI command surface — single source of truth shared by the welcome
// panel's "Commands" section and `regent help`. These are shell subcommands
// (run as `regent <name> …`), distinct from the in-chat slash commands
// (/help, /new, /stop, /approve, /deny) handled inside a chat session.
import { byName, type CommandSpec, groups } from "@app/config/commandSpec.ts";
import { CORE_COMMANDS } from "@app/config/commands/core.ts";
import { OPS_COMMANDS } from "@app/config/commands/ops.ts";

// Every command, as one specification (C.1). The group table below is DERIVED
// from it, so a command can no longer exist in the router and be invisible in
// help, or be listed in help with flags the parser never accepted.
export const COMMAND_SPECS: readonly CommandSpec[] = [...CORE_COMMANDS, ...OPS_COMMANDS];
export const COMMANDS_BY_NAME = byName(COMMAND_SPECS);

// Grouped by category. The welcome panel renders these as `category: a, b, c`.
export const CLI_COMMAND_GROUPS: Record<string, readonly string[]> = groups(COMMAND_SPECS);

// In-chat slash commands (typed inside a chat session, not the shell). Shown in
// the welcome panel's command list so the greeting advertises both surfaces.
export const CHAT_SLASH = [
  "/help",
  "/doctor",
  "/with",
  "/new",
  "/resume",
  "/stop",
  "/btw",
  "/steer",
  "/queue",
  "/goal",
  "/subgoal",
  "/plan",
  "/review",
  "/retry",
  "/undo",
  "/copy",
  "/diff",
  "/rollback",
  "/branch",
  "/worktree",
  "/context",
  "/compact",
  "/usage",
  "/approve",
  "/deny",
] as const;

// Flat list (every command, any group) — used by callers that just need names.
export const CLI_COMMANDS = Object.values(CLI_COMMAND_GROUPS).flat();

// --- `/` slash-command picker (Claude-Code-style autocomplete) ---------------

export interface SlashCommand {
  readonly name: string;
  readonly description: string;
}

// Single source of truth for the in-chat `/` menu: the commands that produce
// output in a chat session (terminal-only ones — chat/setup/debug — are
// omitted) plus the chat-only controls (new/clear/quit). Order = menu order.
export const SLASH_COMMANDS: readonly SlashCommand[] = [
  { name: "mcp", description: "Manage MCP connectors, login, tools and access" },
  { name: "help", description: "List commands and usage" },
  { name: "new", description: "Start a fresh conversation" },
  { name: "clear", description: "Clear the conversation" },
  { name: "stop", description: "Interrupt the running turn" },
  { name: "approve", description: "Approve the pending action" },
  { name: "deny", description: "Deny the pending action" },
  { name: "retry", description: "Ask the last message again" },
  { name: "btw", description: "Ask a side question while Regent works" },
  { name: "steer", description: "Tell Regent something while it works" },
  { name: "queue", description: "What waits to be sent (/queue on|off|clear)" },
  { name: "goal", description: "Keep working until a goal is met" },
  { name: "subgoal", description: "Add something to the running goal" },
  { name: "plan", description: "Read first and propose a plan" },
  { name: "review", description: "Get an independent review of the work" },
  { name: "undo", description: "Forget the last turn (/undo N)" },
  { name: "copy", description: "Copy Regent's last reply" },
  { name: "image", description: "Attach a picture to your next message" },
  { name: "paste", description: "Attach the picture on your clipboard" },
  { name: "prompt", description: "Write your next message in your editor" },
  { name: "diff", description: "What's changed in this folder (git)" },
  { name: "rollback", description: "Put back the files the last turn changed" },
  { name: "branch", description: "Copy this chat to try something else" },
  { name: "worktree", description: "Work in a folder of its own (git)" },
  { name: "context", description: "How full this chat is, and with what" },
  { name: "compact", description: "Sum up the older part of this chat" },
  { name: "focus", description: "Hide Regent's steps, show only replies" },
  { name: "timestamps", description: "Show when each message was said" },
  { name: "thinking", description: "What Regent thought (/thinking show|hide)" },
  { name: "open", description: "Open a file and show it in its folder" },
  { name: "status", description: "Regent + provider status" },
  { name: "resume", description: "Open one of your earlier chats" },
  { name: "sessions", description: "List your chats, or search them" },
  { name: "memory", description: "Browse and manage memory" },
  { name: "learn", description: "Teach Regent a new skill" },
  { name: "init", description: "Write AGENTS.md for this project" },
  { name: "create", description: "Make a motion, mockup or prototype" },
  { name: "with", description: "Use provider/model for one task" },
  { name: "kanban", description: "View and manage the board" },
  { name: "agents", description: "Your agents for tasks on the board" },
  { name: "swarm", description: "Several agents on one request (/swarm on 6)" },
  { name: "mom", description: "Mixture-of-Models groups (create, run)" },
  { name: "model", description: "Show or set the model, effort, thinking and fast mode" },
  { name: "vision", description: "Vision and pointing models" },
  { name: "providers", description: "Manage model providers" },
  { name: "skills", description: "List available skills" },
  { name: "tools", description: "List or toggle tools" },
  { name: "voice", description: "Voice and Live AI for Regent anywhere and Butler" },
  { name: "config", description: "Show configuration" },
  { name: "space", description: "A separate Regent: own keys, settings, chats" },
  { name: "keys", description: "Manage provider API keys" },
  { name: "profile", description: "Your profiles: show, switch, rename, delete" },
  { name: "soul", description: "Show or edit the soul" },
  { name: "about", description: "Show or edit the about" },
  { name: "gateway", description: "Start/stop the messaging gateway" },
  { name: "auth", description: "Manage gateway authorization" },
  { name: "cron", description: "Schedule recurring tasks" },
  { name: "jobs", description: "Background jobs: list, show, steer, pause, resume, cancel <id>" },
  { name: "logs", description: "What the engine wrote down" },
  { name: "doctor", description: "Diagnose configuration" },
  { name: "security", description: "Review security settings" },
  { name: "usage", description: "Tokens and price: this chat, today, 7 days" },
  { name: "insights", description: "Everything Regent used, and where it went" },
  { name: "gatekeeper", description: "Is Jev on, and is it healthy" },
  { name: "why", description: "Jev's latest decision, and why" },
  { name: "version", description: "Show the version" },
  { name: "quit", description: "Exit Regent" },
];

// Matches to show in the `/` picker for the current input, or null when it
// shouldn't open: no leading `/`, or a space already typed (the user has moved
// on to arguments). Prefix match on the command name, case-insensitive.
export function matchSlash(
  input: string,
  own: readonly SlashCommand[] = [],
): readonly SlashCommand[] | null {
  if (!input.startsWith("/") || input.includes(" ")) return null;
  const q = input.slice(1).toLowerCase();
  return [...SLASH_COMMANDS, ...own].filter((c) => c.name.startsWith(q));
}
