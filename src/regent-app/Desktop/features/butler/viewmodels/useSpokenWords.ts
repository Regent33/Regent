'use client';
// Prints Regent's answer while he says it. The words come sentence by sentence,
// each just as its voice begins; the dots of the new ones leave his mouth and
// settle into letters (shared/ui/dots/words). Without lively dots they fade in.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { VOICE_LEAD_MS } from '@/features/butler/data/pointPacer';
import { nextPage, sameWords, startsOver, wordsOf } from '@/features/butler/domain/saidWords';
import type { useCallPaper } from '@/features/butler/viewmodels/useCallPaper';
import { useAppearance } from '@/shared/state/appearance';
import { paper } from '@/shared/ui/dots/paper';
import { print, type Printing } from '@/shared/ui/dots/words';

/** From the news of a sentence to its first letter, and from letter to letter, in
 * ms: a little faster than he speaks, so his words catch up with his voice. */
const [LEAD, PACE] = [300, 60];

/** What he is saying, and since when. */
export interface Speaking {
  readonly text: string;
  readonly began: number;
}

export function useSpokenWords(him: string, call: ReturnType<typeof useCallPaper>, plain: boolean) {
  const { say, layout, settle, mouth } = call;
  /** The canvases of the words on their way. */
  const ink = useRef<HTMLDivElement>(null);
  const words = useMemo(() => wordsOf(him), [him]);
  const [from, setFrom] = useState(0);
  const seen = useRef<readonly string[]>([]);
  const speaking = useRef<Speaking>({ text: '', began: 0 });
  const printing = useRef<Printing[]>([]);
  const lively = useAppearance('dots') === 'lively' && !plain;

  const quiet = () => {
    for (const one of printing.current) one.stop();
    printing.current = [];
  };
  useEffect(() => quiet, []);

  useLayoutEffect(() => {
    const [box, before] = [say.current, seen.current];
    if (box === null) return;
    const turnTo = (page: number) => {
      quiet();
      setFrom(page);
    };
    const over = words.length === 0 || startsOver(before, words);
    if (over && from !== 0) return turnTo(0);
    if (over) quiet();
    const next = over ? 0 : sameWords(before, words);
    const full = settle();
    const beside = layout.current?.beside === true;
    if (!over && next < words.length && (full || !beside)) {
      const page = nextPage(words, from, next);
      if (page !== from) return turnTo(page);
    }
    seen.current = words;
    if (next < words.length) {
      speaking.current = { text: words.slice(next).join(' '), began: performance.now() - VOICE_LEAD_MS };
      const fresh = [...box.querySelectorAll<HTMLElement>('[data-word]')].slice(Math.max(0, next - from));
      const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
      if (lively && !still && ink.current !== null && fresh.length > 0) {
        const at = (): [number, number] => {
          const sheet = paper.host!.getBoundingClientRect();
          return [sheet.left + mouth()[0], sheet.top + mouth()[1]];
        };
        printing.current.push(
          print(ink.current, fresh, at, (letter) => LEAD + letter * PACE),
        );
      }
    }
    // The words have moved: beside him by a little, else up for the box you type in.
    if (next >= words.length && !beside) quiet();
    for (const one of printing.current) one.lay();
    paper.turn(words.length > 0 ? mouth() : undefined);
  }, [words, from, lively, say, layout, settle, mouth]);

  // The window changed its size: the dots on their way find their letters again.
  useEffect(() => {
    if (say.current === null) return undefined;
    const sized = new ResizeObserver(() => {
      for (const one of printing.current) one.lay();
    });
    sized.observe(say.current);
    if (paper.host !== undefined) sized.observe(paper.host);
    return () => sized.disconnect();
  }, [say]);

  return { ink, from, words: words.slice(from), speaking, lively };
}
