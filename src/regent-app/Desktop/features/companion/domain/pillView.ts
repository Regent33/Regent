// What the Regent anywhere pill says in each state: a one-word label for where
// it is (or, once Regent has your question, the question itself), whether
// the mic is open (the bars, which mean only that), and what goes in the
// bubble under the pill. Pure, so every state is decided in one place.
import type { CompanionState } from '@/features/companion/viewmodels/companionSinks';
import type { Questionnaire } from '@/shared/kernel/questionnaire';

/** Keys into the `butler.companion` strings. */
export type Label = 'listening' | 'following' | 'typing' | 'thinking' | 'speaking' | 'problem';

export type Body =
  | { readonly kind: 'hint' }
  | { readonly kind: 'consent' }
  | { readonly kind: 'ask'; readonly questionnaire: Questionnaire }
  | { readonly kind: 'type' }
  | { readonly kind: 'caption'; readonly text: string }
  | { readonly kind: 'error'; readonly text: string }
  | { readonly kind: 'none' };

export interface PillView {
  readonly label: Label;
  /** Your question, shown in the pill in place of the label. */
  readonly heard: string | null;
  /** The mic is open: the bars show. */
  readonly live: boolean;
  readonly body: Body;
}

type Seen = Pick<CompanionState, 'phase' | 'caption' | 'heard' | 'error'> &
  Partial<Pick<CompanionState, 'question'>>;

export function pillView({ phase, caption, heard, error, question = null }: Seen): PillView {
  const said: Body = caption !== '' ? { kind: 'caption', text: caption } : { kind: 'none' };
  const asked: Body | null = question !== null ? { kind: 'ask', questionnaire: question } : null;
  // A waiting question outranks the words: Regent can't go on until it's answered.
  // A voice error can arrive alongside a valid text answer. Keep both.
  const problem: Body | null = asked ?? (error === null
    ? null
    : caption && heard && (phase === 'following' || phase === 'speaking')
      ? { kind: 'caption', text: caption + '  (' + error + ')' }
      : { kind: 'error', text: error });
  const yours = heard !== '' ? heard : null;
  const view = (label: Label, live: boolean, body: Body, shown: string | null = null): PillView => ({
    label,
    heard: shown,
    live,
    body,
  });
  switch (phase) {
    case 'listening':
      return view('listening', true, problem ?? { kind: 'hint' });
    case 'following':
      // Still listening: a missed question is said here, not as a dead end.
      return view('following', true, problem ?? (caption !== '' ? said : { kind: 'hint' }));
    case 'typing':
      return view('typing', false, { kind: 'type' });
    case 'thinking':
      // The question is in the pill; an answer still up from before stays only
      // until a new question replaces it.
      return view('thinking', false, problem ?? (yours !== null ? { kind: 'none' } : said), yours);
    case 'speaking':
      return view('speaking', false, problem ?? said, yours);
    case 'consent':
      return view('problem', false, problem ?? { kind: 'consent' });
    case 'idle':
      return view('problem', false, problem ?? { kind: 'none' });
  }
}
