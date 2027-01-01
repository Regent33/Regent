// The words and options that may follow each command. Checked before the deacon
// starts, because these commands list something when given no word: `regent cron
// delete x` used to print the list and exit 0, as if the job were gone. A
// command that is not here checks its own words. Its options are in its spec.
import { type FlagSpec, looksLikeOption, unknownFlags, withoutValue } from "@app/cli/args.ts";
import { nearest } from "@app/cli/nearest.ts";
import { COMMANDS_BY_NAME } from "@app/config/commands.ts";

const WORDS: Record<string, readonly string[]> = {
  sessions: ["list", "search", "resume"],
  memory: ["pending", "approve", "reject", "list", "pin", "unpin", "forget"],
  library: ["add", "list", "show", "check"],
  import: ["claude-code", "codex"],
  cron: ["list", "add", "remove", "pause", "resume", "run", "edit", "autostart"],
  skills: ["list", "view", "create", "opt-out"],
  tools: ["list", "enable", "disable"],
  jobs: ["list", "show", "diff", "undo", "steer", "pause", "resume", "cancel", "auto"],
  config: ["show", "list", "set", "unset", "validate"],
  space: ["list", "create", "delete"],
  auth: ["status", "operator", "revoke"],
  profile: ["show", "list", "create", "switch", "rename", "delete", "picture"],
  model: ["show", "list", "set", "effort", "thinking", "fast", "local", "fallback", "jobs"],
  status: [],
  insights: [],
  usage: [],
  debug: [],
  logs: [],
  doctor: [],
};

/** What to tell someone whose word this command does not know, or null. */
export function unknownWord(command: string, args: readonly string[]): string | null {
  const words = WORDS[SAME_AS[command] ?? command];
  const word = args[0];
  if (words === undefined || word === undefined || looksLikeOption(word)) return null;
  if (words.includes(word)) return null;
  const known = words.length > 0 ? `use ${words.join(" · ")}` : "it takes no words";
  return `regent ${command} does not know "${word}": ${known}   (regent ${command} --help)`;
}

const SAME_AS: Record<string, string> = {
  job: "jobs",
  agent: "agents",
  helpers: "agents",
  persona: "profile",
  profiles: "profile",
};
/** They refuse a key typed here themselves, and say how to hand one over. */
const ASKS_FOR_A_KEY = new Set(["setup", "voice"]);
/** What is typed here by mistake may be a key, so it is not repeated. */
const SAYS_NOTHING_BACK = new Set(["mcp", "gateway"]);

/** What to tell someone whose option this command does not take, or who forgot its value. */
export function unknownOption(command: string, args: readonly string[]): string | null {
  const listed = SAME_AS[command] ?? command;
  const name = listed === "agents" && args[0] === "mom" ? "mom" : listed;
  const spec = COMMANDS_BY_NAME[name];
  if (spec === undefined) return null;
  const flags: Record<string, FlagSpec> = {};
  for (const flag of spec.flags ?? []) flags[flag.name] = flag;
  if (ASKS_FOR_A_KEY.has(name)) flags.key = { type: "string" };
  const typed = unknownFlags(args, flags)[0]?.split("=")[0];
  if (typed === undefined) {
    const bare = withoutValue(args, flags);
    return bare ? `${bare} needs a value   (regent ${name} --help)` : null;
  }
  const meant = nearest(typed.replace(/^-+/, ""), Object.keys(flags));
  return [
    SAYS_NOTHING_BACK.has(name) ? "unknown option" : `unknown option: ${typed}`,
    meant ? `. Did you mean --${meant}?` : "",
    `   (regent ${name} --help)`,
  ].join("");
}
