// What becomes of a message sent while Regent works. The terminal has the same
// rules in its own promptQueue.ts: the two apps share no code.
import type { TranscriptState } from '@/shared/kernel/transcript';
import type { WhileBusy } from '@/shared/state/whileBusy';

export interface WaitingPrompt {
  readonly id: number;
  readonly text: string;
  readonly attachments?: readonly File[];
}

/** What a submit made while a turn is running should do. */
export type BusySubmit = 'send' | 'barge' | 'queue';

/** Enter does what is chosen, with Ctrl or Cmd it does the other one. Until
 * somebody chooses, it interrupts: that is what people mean when they type over
 * an answer they no longer want. */
export function busySubmitAction(busy: boolean, modifier: boolean, mode: WhileBusy): BusySubmit {
  if (!busy) return 'send';
  return (mode === 'queue') !== modifier ? 'queue' : 'barge';
}

/** Pick the nth acknowledgement, wrapping — a barge-in gets a different line
 * each time instead of the same sentence five times in a row. Deterministic
 * (a counter, not a coin flip) so it never repeats back-to-back. */
export function bargeNotice(options: readonly string[], n: number): string {
  return options[((n % options.length) + options.length) % options.length];
}

/** What waiting messages do once a turn is over. Only an answer that came to
 * its end sends the next one. After Stop, the emergency stop or an error they go
 * back into the box: a message that left by itself would have started the work
 * again that the person had just stopped. */
export function afterTurn(end: TranscriptState['end']): 'send' | 'back' | 'wait' {
  if (end === 'cut') return 'back';
  return end === 'barge' ? 'wait' : 'send';
}
