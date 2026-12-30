import { terminalText } from "@app/cli/ownerIo.ts";
import { tokenize } from "@features/chat/presentation/runChatCommand.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { Text, useInput } from "ink";
import { useEffect, useRef, useState } from "react";
import { mcpCommand } from "./mcpCommand.ts";

type Question = { text: string; secret: boolean; done: (s: string) => void };
const help = [
  "/mcp list · /mcp catalog [search] · /mcp show <name>",
  "/mcp add <name> --preset <id>",
  "/mcp add|edit <name> --url <url> or --command <path> [--arg <value>]",
  "/mcp rename <name> <new-name>",
  "/mcp set <name> [--chat on|off] [--allow-tool <tool> | --allow-all] [--without-asking on|off]",
  "/mcp login <name> [--client-id <public-id>] · /mcp credential <name> (masked)",
  "/mcp connect|disconnect|remove <name>",
].join("\n");

// Use the TUI's existing engine. No subprocess, prompt history or model turn.
export function useMcpCommands(client: IRpcClient, note: (text: string) => void) {
  const active = useRef<AbortController | null>(null);
  const question = useRef<Question | null>(null);
  const [prompt, setPrompt] = useState("");
  const secret = useRef("");
  const finish = (answer: string) => {
    const q = question.current;
    question.current = null;
    secret.current = "";
    setPrompt("Working…");
    q?.done(answer);
  };
  const cancel = () => {
    active.current?.abort();
    finish("");
  };
  useEffect(
    () => () => {
      active.current?.abort();
      question.current?.done("");
      question.current = null;
      secret.current = "";
    },
    [],
  );
  useInput(
    (input, key) => {
      if (key.escape || (key.ctrl && input === "c")) {
        cancel();
        return;
      }
      const q = question.current;
      if (!q) return;
      if (!q.secret) {
        if (key.return || /^[yn]$/i.test(input)) finish(input.toLowerCase());
        return;
      }
      if (key.return) {
        finish(secret.current);
        return;
      }
      if (key.backspace || key.delete) secret.current = secret.current.slice(0, -1);
      else if (
        !key.ctrl &&
        !key.meta &&
        /^[!-~]+$/.test(input) &&
        secret.current.length + input.length <= 16384
      )
        secret.current += input;
      setPrompt(q.text + (secret.current ? "  ••••••" : ""));
    },
    { isActive: !!prompt },
  );
  const run = (line: string, idle: boolean) => {
    if (active.current || !idle) {
      note("Wait for the current action to finish before managing MCP.");
      return;
    }
    const [, ...args] = tokenize(line.trim().replace(/^regent\s+/i, ""));
    if (!args.length || args[0] === "--help") {
      note(help);
      return;
    }
    if (args[0] === "serve") {
      note("Run regent mcp serve in a dedicated terminal.");
      return;
    }
    const controller = new AbortController();
    active.current = controller;
    const output: string[] = [];
    const ask = (text: string, masked = false) =>
      new Promise<string>((done) => {
        if (controller.signal.aborted) {
          done("");
          return;
        }
        const label = terminalText(text) + (masked ? " (hidden, Enter to save)" : " [y/N]");
        question.current = { text: label, secret: masked, done };
        setPrompt(label);
      });
    setPrompt("Working…");
    void mcpCommand("", args, {
      withClient: (_, fn) => fn(client),
      signal: controller.signal,
      line: (s) => {
        if (s.startsWith("Complete sign-in")) setPrompt(s);
        else output.push(s);
      },
      error: (s) => output.push(s),
      ask: async (q) => (await ask(q)) === "y",
      secret: async (label) => ask(label, true),
    })
      .catch(() => output.push("Could not complete this MCP action."))
      .finally(() => {
        active.current = null;
        setPrompt("");
        note(
          controller.signal.aborted
            ? "MCP action interrupted. Check /mcp list."
            : output.join("\n") || "MCP action cancelled.",
        );
      });
  };
  return { run, active: !!prompt, view: prompt ? <Text>{prompt} · Esc to cancel</Text> : null };
}
