// The chat's own slash commands, handled here and never sent to the model;
// every other command runs through the real CLI (runChatCommand) so the chat
// mirrors the shell. Split from ChatView (file-size rule).
import { helpText } from "@app/cli/help.ts";
import { COPY } from "@app/config/brand.ts";
import { copyText } from "@features/chat/data/clipboard.ts";
import { git } from "@features/chat/data/refs.ts";
import type { ChatPort } from "@features/chat/domain/chatPort.ts";
import { lastReply, lastThought, preview, turnCount } from "@features/chat/domain/history.ts";
import type { ChatState } from "@features/chat/domain/transcript.ts";
import { attachClipboard, attachImageFile } from "@features/chat/presentation/attachCommands.ts";
import type { Look } from "@features/chat/presentation/components/Transcript.tsx";
import { writeInEditor } from "@features/chat/presentation/editorPrompt.ts";
import { runChatCommand } from "@features/chat/presentation/runChatCommand.ts";
import type { Rewind } from "@features/chat/presentation/useChat.ts";
import {
  branch,
  rollback,
  steer,
  subgoal,
  usage,
  worktree,
} from "@features/chat/presentation/workCommands.ts";

export interface ChatCommandContext {
  readonly state: ChatState;
  readonly port: ChatPort;
  readonly cwd: string;
  readonly home: string;
  readonly exit: () => void;
  readonly note: (text: string) => void;
  /** Leaves this chat for an empty one. */
  readonly startNew: () => void;
  readonly interrupt: () => void;
  readonly respond: (approved: boolean) => void;
  /** Sends a prompt now, or queues it behind the running turn. */
  readonly deliver: (text: string) => void;
  /** `/queue`: what waits, whether messages wait, or one that shall. */
  readonly queue: (rest: string) => void;
  readonly rewind: (turns: number) => Promise<Rewind>;
  readonly attach: (name: string, base64: string) => Promise<string | undefined>;
  readonly aside: (text: string) => Promise<string>;
  /** Opens another chat: the one named, or one picked from a list. */
  readonly resume: (typed: string) => Promise<void>;
  /** `/context` and `/compact`. */
  readonly context: { show: () => Promise<void>; compact: () => Promise<void> };
  /** The folder this chat's own commands use from now on. */
  readonly moveTo: (folder: string) => void;
  readonly look: Look;
  readonly setLook: (look: Look) => void;
}

const failed = (e: unknown) =>
  (e instanceof Error ? e.message : String(e)).trim().split("\n").pop() ?? "failed";

/** `/copy`: the last reply onto the clipboard. */
function copy(c: ChatCommandContext) {
  const text = lastReply(c.state.entries);
  if (!text) return c.note("nothing to copy yet");
  void copyText(text).then((how) =>
    c.note(
      how === "clipboard"
        ? "✓ copied the last reply"
        : "✓ asked the terminal to copy the last reply",
    ),
  );
}

/** `/diff`: what's changed in the working folder, at a glance. */
function diff(c: ChatCommandContext): void {
  void Promise.all([
    git(c.cwd, ["status", "--short"]),
    git(c.cwd, ["diff", "--stat", "--no-color", "HEAD"]),
  ])
    .then(([status, stat]) =>
      c.note(`${status}\n\n${stat}\n\n(@diff sends the full diff to Regent)`),
    )
    .catch((e) => c.note(`/diff: ${failed(e)}`));
}

/** `/btw <question>`: asked beside the running turn, never added to it. */
function btw(c: ChatCommandContext, question: string) {
  if (!question) return c.note("usage: /btw <question>");
  c.note(`btw › ${question}`);
  void c.aside(question).then((answer) => c.note(answer));
}

/** `/undo [N]` and `/retry` cut history a running turn is still writing. */
function busy(c: ChatCommandContext): boolean {
  if (c.state.phase === "idle") return false;
  c.note("a turn is running; /stop it first");
  return true;
}

/** `/undo [N]`: Regent forgets the last N turns (they stay on screen). */
function undo(c: ChatCommandContext, arg: string) {
  if (busy(c)) return;
  const turns = turnCount(arg);
  void c.rewind(turns).then((r) => {
    if (r.kind === "none")
      return c.note(turns === 1 ? "nothing to undo" : `this chat doesn't have ${turns} turns yet`);
    if (r.kind === "failed") return c.note(`/undo: ${r.why}`);
    const what = turns === 1 ? "the last turn" : `the last ${turns} turns`;
    c.note(`↶ undid ${what}, from "${preview(r.typed)}"; Regent no longer sees it`);
  });
}

/** `/retry`: the last message again, as a fresh turn. */
function retry(c: ChatCommandContext) {
  if (busy(c)) return;
  void c.rewind(1).then((r) => {
    if (r.kind === "none") return c.note("nothing to retry");
    if (r.kind === "failed") return c.note(`/retry: ${r.why}`);
    c.note(`↻ asking again: "${preview(r.typed)}"`);
    c.deliver(r.typed);
  });
}

/** `/focus` and `/timestamps`: switches for how the chat looks from here on. */
function toggle(c: ChatCommandContext, what: keyof Look, on: string, off: string) {
  const look = { ...c.look, [what]: !c.look[what] };
  c.setLook(look);
  c.note(look[what] ? on : off);
}

/** `/thinking`: reads the last thought; `show` and `hide` are the
 * `chat.show_thinking` setting, `on` and `off` the model's own switch. */
function thinking(c: ChatCommandContext, word: string) {
  if (!word) return c.note(lastThought(c.state) ?? COPY.noThought);
  if (/^(on|off|status)$/i.test(word))
    return runChatCommand(c.home, `model thinking ${word}`, c.note);
  if (!/^(show|hide)$/i.test(word)) return c.note("usage: /thinking, or /thinking show|hide");
  const show = word.toLowerCase() === "show";
  runChatCommand(c.home, `config set chat.show_thinking ${show}`, (said) =>
    c.note(said.startsWith("set ") ? (show ? COPY.thinkingShown : COPY.thinkingHidden) : said),
  );
}

export function runCommand(line: string, c: ChatCommandContext) {
  const cmd = (line.trim().split(/\s+/)[0] ?? "").toLowerCase();
  const rest = line.trim().slice(cmd.length).trim();
  switch (cmd) {
    case "quit":
    case "exit":
      return c.exit();
    case "help":
      return c.note(helpText());
    case "new":
    case "clear":
      return c.startNew();
    case "stop":
      return c.state.phase === "busy" ? c.interrupt() : c.note("nothing is running");
    case "approve":
    case "deny":
      if (line.trim().length !== cmd.length) return c.note(`Send /${cmd} on its own.`);
      return c.state.phase === "approving"
        ? c.respond(cmd === "approve")
        : c.note(`nothing to ${cmd}`);
    // MODEL commands: the deacon rewrites them, so they travel the chat
    // pipeline, not runChatCommand (no such CLI verb).
    case "learn":
    case "init":
    case "create":
    case "with":
    case "plan":
    case "review":
      return c.deliver(`/${line.trim()}`);
    case "goal":
      return rest
        ? c.deliver(`/${line.trim()}`)
        : c.note("usage: /goal <what should be true when it's done>");
    case "steer":
      return void steer(c, rest);
    case "queue":
      return c.queue(rest);
    case "subgoal":
      return void subgoal(c, rest);
    case "branch":
      return void branch(c);
    case "resume":
      return busy(c) ? undefined : void c.resume(rest);
    case "rollback":
      return void rollback(c, rest);
    case "context":
      return void c.context.show();
    case "compact":
      return void c.context.compact();
    case "usage":
      return void usage(c);
    case "worktree":
      return void worktree(c, rest);
    case "focus":
      return toggle(
        c,
        "focus",
        "◎ showing only your messages and Regent's replies; /focus again for everything",
        "◎ showing Regent's steps again",
      );
    case "timestamps":
      return toggle(c, "times", "◷ showing when each message was said", "◷ times are off");
    case "thinking":
      return thinking(c, rest);
    case "copy":
      return copy(c);
    case "diff":
      return diff(c);
    case "btw":
      return btw(c, rest);
    case "image":
      return void attachImageFile(c, rest);
    case "paste":
      return void attachClipboard(c);
    case "prompt": {
      const { text, error } = writeInEditor(rest);
      if (error) return c.note(`⚠ /prompt: ${error}`);
      return text ? c.deliver(text) : c.note("nothing written, so nothing sent");
    }
    case "undo":
      return undo(c, rest);
    case "retry":
      return retry(c);
    // The terminal spells it `regent gatekeeper why`.
    case "why":
      return runChatCommand(c.home, "gatekeeper why", c.note);
    case "":
      return c.note("type a command: /help for the list");
    default:
      c.note(`⚙ ${line.trim()}`);
      runChatCommand(c.home, line, c.note);
  }
}
