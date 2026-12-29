'use client';
// What was said last, as it stands on the page: your words, and Regent's answer
// under them. The call clears its answer the moment the voice ends; here it
// stays a little so it can be read, then leaves, or makes way as the next turn
// begins.
import { useEffect, useMemo, useState } from 'react';
import { type ButlerState, captionText } from '@/features/butler/domain/phase';

export interface ShownWords {
  readonly you: string;
  readonly him: string;
  /** The answer is dissolving (app/call.css). */
  readonly leaving: boolean;
}

const NOTHING: ShownWords = { you: '', him: '', leaving: false };
/** An answer stays this long after the voice, and takes this long to go, in ms. */
const [STAY, GO] = [4200, 260];

export function useShownWords({ phase, heard, reply, log }: ButlerState): ShownWords {
  const [shown, setShown] = useState(NOTHING);
  const him = useMemo(() => captionText(reply), [reply]);
  // Saying the same thing twice is two turns.
  const turns = log.filter((entry) => entry.who === 'you').length;
  useEffect(() => {
    if (phase === 'thinking') setShown(NOTHING);
  }, [phase]);
  useEffect(() => {
    if (heard !== '') setShown({ you: heard, him, leaving: false });
    // eslint-disable-next-line react-hooks/exhaustive-deps -- the answer has its own effect
  }, [heard, turns]);
  useEffect(() => {
    if (him !== '') setShown((now) => ({ ...now, him, leaving: false }));
  }, [him]);
  useEffect(() => {
    if (phase !== 'listening') return undefined;
    const leave = window.setTimeout(() => setShown((now) => ({ ...now, leaving: true })), STAY);
    const gone = window.setTimeout(() => setShown(NOTHING), STAY + GO);
    return () => {
      window.clearTimeout(leave);
      window.clearTimeout(gone);
    };
  }, [phase, him]);
  return shown;
}
