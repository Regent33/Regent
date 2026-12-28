// Shared only by the microphone loop and response timing in Everywhere and Butler.
export const answerTargetMs = { preferred: 200, limit: 350 } as const;

export function answerBand(ms: number) {
  if (ms <= answerTargetMs.preferred) return 'fast';
  return ms <= answerTargetMs.limit ? 'in range' : 'late';
}

/** What is known of their words when they pause. `whole`: all of it was said.
 * `more`: they only stopped to think. `some`: heard, and it could be either.
 * `unknown`: nothing heard yet. */
export type Said = 'whole' | 'more' | 'some' | 'unknown';

/** How long they have to be quiet before it is Regent's turn. People pause for
 * 200 to 500 ms in the middle of what they say: at 200 ms he cut them off (owner,
 * 2026-12-27). He starts to think at the first pause (`earlySpeech`), so the
 * wait only shows when an answer would have been there sooner. */
const PAUSE_MS: Record<Said, number> = { whole: 460, some: 640, more: 1500, unknown: 680 };
/** A few words nobody has understood yet are mostly a beginning. */
const FEW = { voicedMs: 600, pauseMs: 1190 };
export const SHORTEST_PAUSE_MS = PAUSE_MS.whole;

export function turnIsOver(said: Said, quietMs: number, voicedMs: number): boolean {
  const few = said === 'unknown' && voicedMs < FEW.voicedMs;
  return quietMs >= (few ? FEW.pauseMs : PAUSE_MS[said]);
}
