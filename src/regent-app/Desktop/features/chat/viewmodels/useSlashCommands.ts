// The `/`-completion command catalog via `commands.list`: Regent's own, and with
// a chat those its project brings along (`.regent/commands`, `.regent/skills`).
// Asked for each time the menu opens, for a new one may have been written; what
// was there before shows until the answer comes. `enabled` gates it, so plain
// (non-Tauri) dev/prerender never issues the RPC.
import { useEffect, useState } from 'react';
import { whatItDoes } from '@/features/chat/data/subCommands';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';

export interface SlashCommand {
  readonly name: string;
  readonly description: string;
}

interface Row extends SlashCommand {
  /** From the project, in its own words. */
  readonly project?: boolean;
}

const NO_CHAT = '';
const known = new Map<string, readonly SlashCommand[]>();

export function useSlashCommands(enabled: boolean, sessionId?: string): readonly SlashCommand[] {
  const chat = sessionId ?? NO_CHAT;
  const [, drawAgain] = useState(0);

  useEffect(() => {
    if (!enabled) return;
    let alive = true;
    const of = sessionId === undefined ? {} : { session_id: sessionId };
    void deaconRequest<Row[]>('commands.list', of).then((result) => {
      if (!result.ok || !Array.isArray(result.value)) return;
      const told = (c: Row) => (c.project ? c : { ...c, description: whatItDoes(c.name, c.description) });
      known.set(chat, result.value.map(told));
      if (alive) drawAgain((n) => n + 1);
    });
    return () => {
      alive = false;
    };
  }, [enabled, chat, sessionId]);

  return known.get(chat) ?? known.get(NO_CHAT) ?? [];
}
