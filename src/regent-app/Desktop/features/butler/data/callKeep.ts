// "Should Regent remember this?" on a call. The voice server says what waits
// once his answer is over (`keep`), asks it aloud, and takes a spoken yes or
// no; here is the card for the same question. The next thing you say takes it
// away: it still waits in the chat and in Settings.
import { sendQuestionAnswer } from '@/features/butler/data/callAnswer';
import { createStore, useStore } from '@/shared/state/store';

export interface CallKeep {
  readonly id: string;
  readonly content: string;
  /** The answer didn't arrive, or it couldn't be saved. */
  readonly lost?: boolean;
}

const store = createStore<{ readonly save: CallKeep | null }>({ save: null });
export const useCallKeep = (): CallKeep | null => useStore(store, (s) => s.save);
export const callKeep = (): CallKeep | null => store.getState().save;
export const dropKeep = (): void => store.setState({ save: null });

/** One line of a call: a save that waits, `null` when it was decided aloud,
 * or a new thing you said. */
export function keepLine(line: { readonly keep?: unknown; readonly heard?: string }): void {
  if (line.keep === undefined) {
    if (line.heard !== undefined && line.heard.trim() !== '' && callKeep() !== null) dropKeep();
    return;
  }
  const { id, content } = (line.keep ?? {}) as Partial<CallKeep>;
  store.setState({ save: typeof id === 'string' && typeof content === 'string' ? { id, content } : null });
}

export async function decideKeep(yes: boolean, send = sendQuestionAnswer): Promise<void> {
  const save = callKeep();
  if (save === null) return;
  dropKeep();
  const answers = [['remember', { kind: 'confirmed', yes }]] as const;
  const done = await send({ questionnaire_id: save.id, answers, cancelled: false });
  if (!done && callKeep() === null) store.setState({ save: { ...save, lost: true } });
}
