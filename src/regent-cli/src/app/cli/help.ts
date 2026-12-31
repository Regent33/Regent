import { EXIT } from "@app/cli/exit.ts";
import { nearest } from "@app/cli/nearest.ts";
import { err, out, printError } from "@app/cli/runtime.ts";
// `regent version` and `regent help`.
import { BRAND } from "@app/config/brand.ts";
import { CLI_COMMAND_GROUPS, CLI_COMMANDS, COMMANDS_BY_NAME } from "@app/config/commands.ts";
import { style } from "@shared/ui/style.ts";

export const CLI_VERSION = BRAND.version;

export function printVersion(): number {
  out(`regent ${CLI_VERSION}`);
  return 0;
}

const id = <T>(s: T) => s;

// The full help text, built from CLI_COMMAND_GROUPS + COMMAND_HELP (single
// source). `color` paints it for the shell (`regent help`); plain text is used
// for the in-chat `/help` note (embedded ANSI would corrupt Ink's layout).
function helpLines(color: boolean): string[] {
  const head = color ? style.heading : id<string>;
  const grp = color ? style.teal : id<string>;
  const dim = color ? style.grey : id<string>;
  const bold = color ? style.bold : id<string>;
  const lines: string[] = [
    `${bold("regent")}: ${BRAND.tagline}`,
    "",
    head("Usage"),
    "  regent                   open a chat",
    "  regent --continue        go on with your last chat",
    '  regent ask "a question"  one answer, right here (it is kept with your chats)',
    "  regent setup             choose who answers: a provider, a model, a key",
    "  regent <command> [args]  one of the commands below; add --help for its options",
    "",
    `${head("Commands")}`,
  ];
  for (const [group, names] of Object.entries(CLI_COMMAND_GROUPS)) {
    lines.push(grp(`  ${group}`));
    for (const name of names) {
      lines.push(`    ${name.padEnd(10)} ${dim(COMMANDS_BY_NAME[name]?.summary ?? "")}`);
    }
  }
  lines.push(
    "",
    `${head("In a chat")}`,
    `  ${"/help".padEnd(10)} ${dim("show this help")}`,
    `  ${"/doctor".padEnd(10)} ${dim("find out why Regent doesn't answer")}`,
    `  ${"/new".padEnd(10)} ${dim("start a new chat (also /clear)")}`,
    `  ${"/resume".padEnd(10)} ${dim("open an earlier chat: pick one, or /resume its title")}`,
    `  ${"/stop".padEnd(10)} ${dim("stop what Regent is doing (also Esc)")}`,
    `  ${"/btw".padEnd(10)} ${dim("ask something else while Regent works")}`,
    `  ${"/steer".padEnd(10)} ${dim("tell Regent something while he works")}`,
    `  ${"/goal".padEnd(10)} ${dim("keep working until a goal is met: /goal all tests pass")}`,
    `  ${"/subgoal".padEnd(10)} ${dim("add something to the goal while Regent works on it")}`,
    `  ${"/plan".padEnd(10)} ${dim("read first and propose a plan; nothing changes yet")}`,
    `  ${"/review".padEnd(10)} ${dim("an independent review of the changes, or of what you name")}`,
    `  ${"/retry".padEnd(10)} ${dim("ask the last message again")}`,
    `  ${"/undo".padEnd(10)} ${dim("Regent forgets the last turn (/undo 3: the last three)")}`,
    `  ${"/copy".padEnd(10)} ${dim("copy Regent's last reply")}`,
    `  ${"/diff".padEnd(10)} ${dim("what's changed in this folder (git)")}`,
    `  ${"/rollback".padEnd(10)} ${dim("the files the last turn changed; /rollback yes puts them back")}`,
    `  ${"/branch".padEnd(10)} ${dim("copy this chat, to try something else in the copy")}`,
    `  ${"/worktree".padEnd(10)} ${dim("work in a folder of its own, on its own git branch")}`,
    `  ${"/context".padEnd(10)} ${dim("how full this chat is, and what fills it")}`,
    `  ${"/compact".padEnd(10)} ${dim("sum up the older part of this chat")}`,
    `  ${"/usage".padEnd(10)} ${dim("tokens and price: this chat, today, the last 7 days")}`,
    `  ${"/focus".padEnd(10)} ${dim("hide Regent's steps (/timestamps: show when things were said)")}`,
    `  ${"/thinking".padEnd(10)} ${dim("read what Regent thought (/thinking hide: don't show it)")}`,
    `  ${"/approve".padEnd(10)} ${dim("say yes to what Regent asks (also /deny)")}`,
    `  ${"/quit".padEnd(10)} ${dim("leave Regent (also /exit)")}`,
    dim("  and any command above with a / in front: /status, /kanban list, /profile"),
    "",
    `${head("In a message")}`,
    `  ${"@file:path".padEnd(14)} ${dim('a file (quote a path with spaces: @file:"my notes.md")')}`,
    `  ${"@folder:path".padEnd(14)} ${dim("a folder's listing")}`,
    `  ${"@diff".padEnd(14)} ${dim("uncommitted changes (@staged: staged ones)")}`,
    `  ${"@git:5".padEnd(14)} ${dim("the last 5 commits")}`,
    `  ${"@url:https://…".padEnd(14)} ${dim("a web page's text")}`,
    "",
    dim("Everywhere:  --space <name>  use a separate Regent, with chats and settings of its own"),
  );
  return lines;
}

/** Plain-text help for the in-chat `/help` note. */
export function helpText(): string {
  return helpLines(false).join("\n");
}

/**
 * Print the full help.
 */
export function printHelp(): number {
  out(helpLines(true).join("\n"));
  return 0;
}

/**
 * The unrecognised-invocation path. Diagnosing an option as an option matters:
 * reporting `--nosuchopt` as an "unknown command" sends the reader looking for
 * a subcommand that never existed. Two lines, not the 90 of the full help,
 * which pushed the mistake off the screen. Everything goes to stderr: a failed
 * invocation must leave stdout empty for whoever is reading the pipe.
 */
export function printUnknown(command: string, isOption: boolean): number {
  printError(`${isOption ? "unknown option" : "unknown command"}: ${command}`);
  const meant = isOption
    ? nearest(command, ["--continue", "--help", "--version", "--space"])
    : nearest(command, [...CLI_COMMANDS, "help"]);
  err(`${meant ? `Did you mean \`regent ${meant}\`? ` : ""}\`regent help\` shows all commands.`);
  return EXIT.usage;
}

/**
 * Full help for one command, rendered from its spec entry (C.2). This used to
 * print a single line and no flags at all — `regent code --help` told you
 * nothing about `--yes`. It still answers locally: a stuck deacon must never be
 * able to hang the help text.
 */
export function printCommandHelp(command: string): number {
  const spec = COMMANDS_BY_NAME[command];
  if (!spec) return printUnknown(command, command.startsWith("-"));
  const pad = (rows: ReadonlyArray<readonly [string, string]>) => {
    const w = Math.max(...rows.map(([k]) => k.length));
    for (const [k, v] of rows) out(`  ${k.padEnd(w)}  ${style.grey(v)}`);
  };

  out(`${style.bold(`regent ${spec.name}`)}: ${spec.summary}`);
  out("");
  out(style.heading("Usage"));
  for (const line of spec.usage ?? [`regent ${spec.name}`]) out(`  ${line}`);
  if (spec.subcommands) {
    out("");
    out(style.heading("Subcommands"));
    pad(spec.subcommands);
  }
  if (spec.flags) {
    out("");
    out(style.heading("Flags"));
    pad(
      spec.flags.map(
        (f) =>
          [
            `--${f.name}${f.alias ? `, -${f.alias}` : ""}${f.type === "string" ? " <value>" : ""}`,
            f.doc,
          ] as const,
      ),
    );
  }
  if (spec.exitCodes) {
    out("");
    out(style.heading("Exit codes"));
    pad(spec.exitCodes);
  }
  if (spec.examples) {
    out("");
    out(style.heading("Examples"));
    for (const e of spec.examples) out(`  ${e}`);
  }
  if (spec.needsDeacon) {
    out("");
    out(style.grey("If it doesn't work: `regent doctor`."));
  }
  if (spec.seeAlso)
    out(style.grey(`See also: ${spec.seeAlso.map((s) => `regent ${s}`).join(" · ")}`));
  return 0;
}
