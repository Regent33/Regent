// Runs a Regent CLI command from inside the chat by invoking the CLI itself as
// a subprocess (so every command + subcommand behaves exactly as in a terminal)
// and returns its plain-text output for a transcript note. Interactive or
// long-running commands are refused with a hint — they need a real terminal.
import { spawn } from "node:child_process";

// Interactive / terminal-owning commands can't run as a captured subprocess from
// inside the chat TUI: `call` prints a private voice-call link (needs a real
// TTY), `setup` is a wizard, `mcp` is routed directly in ChatView and must never be replayed, `chat` would nest.
const TERMINAL_ONLY = new Set(["chat", "setup", "call"]);

// Long enough for a command that asks a model (`/mom run`, `/ask`, `/code`):
// at 30 seconds those were cut off and shown as "(no output)".
const LIMIT_MS = 10 * 60_000;

/** Shell-style tokenizer: whitespace splits, `"…"`/`'…'` group (quotes
 *  stripped). Without this, `/agents create x --prompt "senior reviewer"`
 *  reached the CLI as four broken args — create-style commands were unusable
 *  from chat. */
export function tokenize(line: string): string[] {
  const parts: string[] = [];
  let current = "";
  let quote: '"' | "'" | null = null;
  let any = false;
  for (const ch of line) {
    if (quote) {
      if (ch === quote) quote = null;
      else current += ch;
    } else if (ch === '"' || ch === "'") {
      quote = ch;
      any = true; // an empty quoted arg ("") still counts as an argument
    } else if (/\s/.test(ch)) {
      if (current || any) parts.push(current);
      current = "";
      any = false;
    } else {
      current += ch;
    }
  }
  if (current || any) parts.push(current);
  return parts;
}

export function runChatCommand(home: string, raw: string, onDone: (text: string) => void): void {
  const line = raw.trim().replace(/^regent\s+/i, "");
  const parts = tokenize(line);
  const cmd = (parts[0] ?? "").toLowerCase();
  if (cmd === "mcp") {
    onDone("Use /mcp in chat, or run regent mcp serve in a terminal.");
    return;
  }
  if (!cmd) {
    onDone("type a command, such as /status, /kanban list, /insights");
    return;
  }
  // `edit` is not here: `/cron edit <id> --name x` needs no terminal, and the
  // ones that open an editor say so themselves.
  if (TERMINAL_ONLY.has(cmd) || parts.includes("-f") || parts.includes("--follow")) {
    onDone(
      `\`${line}\` is interactive or long-running. Run it in a terminal. Read-only commands work here (e.g. /status, /kanban list, /insights, /tools).`,
    );
    return;
  }

  // In the compiled binary, execPath IS the CLI; in dev (`bun run`) it's bun, so
  // re-invoke the entry script. NO_COLOR keeps the captured output clean.
  const compiled = process.env.DEV === "false";
  const argv = compiled ? parts : [process.argv[1] ?? "", ...parts];
  let buf = "";
  try {
    const child = spawn(process.execPath, argv, {
      // Nobody can type into it from here. Left open, `/ask` and `/keys set`
      // waited for input that never came.
      stdio: ["ignore", "pipe", "pipe"],
      env: { ...process.env, REGENT_HOME: home, NO_COLOR: "1" },
    });
    const cap = (d: Buffer) => {
      buf += d.toString();
    };
    child.stdout?.on("data", cap);
    child.stderr?.on("data", cap);
    const timer = setTimeout(() => {
      buf += "\n(stopped after 10 minutes; run it in a terminal instead)";
      child.kill();
    }, LIMIT_MS);
    child.on("close", () => {
      clearTimeout(timer);
      onDone(buf.trim() || "(no output)");
    });
    child.on("error", (e) => {
      clearTimeout(timer);
      onDone(`failed to run: ${e.message}`);
    });
  } catch (e) {
    onDone(`failed to run: ${e instanceof Error ? e.message : String(e)}`);
  }
}
