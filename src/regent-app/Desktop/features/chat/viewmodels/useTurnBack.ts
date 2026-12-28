// Edit and Try again: the chat goes back to before a message, and the message
// is sent once more. The engine cuts first; only then does the screen.
import { useMemo, useRef, type Dispatch } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import type { ChatEvent, TranscriptItem } from '@/shared/kernel/transcript';
import type { TurnTools } from '@/shared/ui/turnTools';
import type { HistoryRow } from '@/features/chat/data/eventDetails';
import { isLocalCommand, parseSlashCommand } from '@/features/chat/data/localCommands';
import { askedAt, attachedPaths, storedId } from '@/features/chat/domain/turnBack';
import type { ChatSession } from './useChatSession';

/** Regent never saw a command the App answered itself. */
const wasSent = (text: string): boolean => {
  const command = parseSlashCommand(text);
  return command === undefined || !isLocalCommand(command.name);
};

/** `/goal tidy up` is saved as an instruction that holds "tidy up". */
const wordsOf = (text: string): string => (parseSlashCommand(text) === undefined ? text : text.replace(/^\s*\/\S+/, '')).trim();

export function useTurnBack({ sessionId, items, busy, submit, dispatch }: {
  sessionId: string | undefined;
  items: readonly TranscriptItem[];
  busy: boolean;
  submit: ChatSession['submit'];
  dispatch: Dispatch<ChatEvent>;
}): TurnTools {
  // Read at the click: a new object for every word that arrives would draw
  // every message again.
  const now = useRef({ sessionId, items, submit });
  now.current = { sessionId, items, submit };
  const going = useRef(false);

  return useMemo(() => {
    const back = async (at: number, text?: string): Promise<void> => {
      const { sessionId: id, items: all, submit: send } = now.current;
      const item = all[at];
      if (going.current || item?.kind !== 'user') return;
      going.current = true;
      try {
        let files: string[] = [];
        if (id !== undefined) {
          const history = await deaconRequest<HistoryRow[]>('session.history', { session_id: id });
          const row = history.ok ? storedId(history.value, all, at) : undefined;
          const isLast = !all.slice(at + 1).some((i) => i.kind === 'user');
          if (row === undefined && !(history.ok && isLast)) {
            dispatch({ type: 'notice', text: t().chat.turn.cantGoBack, tone: 'warn' });
            return;
          }
          if (!item.unsent) {
            // The newest without a row: the chat was shortened, or a command was
            // written out. The engine knows its last message by these words.
            const which = row === undefined ? { newest: wordsOf(item.text) } : { message_id: row };
            const cut = await deaconRequest<{ removed?: boolean; text?: string }>('session.rewind', { session_id: id, ...which });
            const gone = cut.ok && cut.value?.removed === true;
            // Not its last one either: it was never saved, so nothing has to go.
            if (!gone && !(cut.ok && row === undefined)) {
              dispatch({ type: 'notice', text: cut.ok ? t().chat.turn.cantGoBack : cut.error.message, tone: 'warn' });
              return;
            }
            if (gone) files = attachedPaths(cut.value.text ?? '');
          }
        }
        dispatch({ type: 'rewound', at });
        send(text ?? item.text, undefined, files);
      } finally {
        going.current = false;
      }
    };
    return {
      ready: !busy,
      mine: wasSent,
      edit: (at, text) => void back(at, text),
      again: (at) => void back(askedAt(now.current.items, at)),
    };
  }, [busy, dispatch]);
}
