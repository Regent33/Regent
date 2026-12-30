'use client';
// REGENT, in the App on a new chat and in Setup: black print on white paper,
// mother-of-pearl on black, with the shades' glare crossing it every few
// seconds. Under the pointer the letters open into the paper's own dots
// (letters.ts).
import { useEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { useAppearance } from '@/shared/state/appearance';
import { letters } from './letters';
import { pearl } from './pearl';

export function Wordmark({ className = '' }: { className?: string }) {
  const mark = useRef<HTMLHeadingElement>(null);
  const dots = useAppearance('dots');
  const word = t().home.wordmark;
  useEffect(() => {
    const at = mark.current;
    const sheet = at?.closest<HTMLElement>('[data-paper]');
    if (at === null || sheet === null || sheet === undefined) return undefined;
    // Its colours at once, then only after the sheet has come to rest: they
    // change slowly over the sheet, and each picture restyles the whole App.
    let rest = 0;
    const sized = new ResizeObserver(() => {
      window.clearTimeout(rest);
      if (rest === 0) pearl(at, sheet);
      rest = window.setTimeout(() => pearl(at, sheet), 150);
    });
    sized.observe(sheet);
    sized.observe(at); // its font may come after it
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const off = dots === 'off' || calm ? undefined : letters(at, sheet);
    return () => {
      window.clearTimeout(rest);
      sized.disconnect();
      off?.();
    };
  }, [dots]);
  return (
    <h1 ref={mark} data-words className={`wordmark w-max ${className}`}>
      {word}
      <span aria-hidden className="wordmark-light" data-shade="" data-word={word} />
      <span aria-hidden className="wordmark-light" data-word={word} />
    </h1>
  );
}
