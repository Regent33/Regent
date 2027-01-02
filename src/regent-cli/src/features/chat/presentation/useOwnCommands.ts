// The commands the project itself brings along: `.regent/commands/deploy.md` is
// `/deploy`, and a skill in `.regent/skills` is one too. The engine finds them
// and tells the model which was called.
import type { SlashCommand } from "@app/config/commands.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { useEffect, useState } from "react";

type Row = SlashCommand & { readonly project?: boolean };

/** `messages`: how long the chat is. Each new one is a moment to look again:
 *  Regent may just have written a command. */
export function useOwnCommands(client: IRpcClient, sessionId: string, messages: number) {
  const [own, setOwn] = useState<readonly SlashCommand[]>([]);
  useEffect(() => {
    if (messages < 0) return;
    let here = true;
    void client.call<Row[]>("commands.list", { session_id: sessionId }).then((answer) => {
      if (here && answer.ok && Array.isArray(answer.value)) {
        setOwn(answer.value.filter((row) => row.project === true));
      }
    });
    return () => {
      here = false;
    };
  }, [client, sessionId, messages]);
  return own;
}

/** Whether `line`, without its `/`, calls one of them. */
export const callsOwn = (line: string, own: readonly SlashCommand[]): boolean => {
  const word = /^\S+/.exec(line)?.[0].toLowerCase();
  return own.some((command) => command.name === word);
};
