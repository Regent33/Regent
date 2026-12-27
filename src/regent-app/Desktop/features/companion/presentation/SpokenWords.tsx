'use client';
// Regent's answer, typing itself in under the pill as it is said: a soft edge
// uncovers the letters behind a small lit caret (app/typed.css), and the
// bubble grows around them, wider with the caret and taller line by line. The
// words are laid out whole from the start, so they stay put while it grows.
import { type CSSProperties, useLayoutEffect, useRef } from 'react';
import { growth, type Typed, typeOut } from '@/features/companion/domain/typeOut';

const LINES = 4;

export function SpokenWords({ text }: { text: string }) {
  const frame = useRef<HTMLDivElement>(null);
  const typed = useRef<readonly Typed[]>([]);
  /** Each word's wait, fixed when it is added: changing it restarts the word. */
  const waits = useRef<number[]>([]);
  const words = text.split(/\s+/).filter(Boolean);
  const now = performance.now();
  typed.current = typeOut(words, typed.current, now);
  for (const word of typed.current.slice(waits.current.length)) waits.current.push(word.at - now);

  useLayoutEffect(() => {
    const el = frame.current;
    const page = el?.firstElementChild as HTMLElement | null | undefined;
    if (!el || !page) return;
    const spots = [...page.querySelectorAll<HTMLElement>('.typed-word')].map((word) => ({
      right: word.offsetLeft + word.offsetWidth,
      bottom: word.offsetTop + word.offsetHeight,
    }));
    const { widths, heights } = growth(spots, typed.current, LINES * (spots[0]?.bottom ?? 0));
    const start = performance.now();
    const left = Math.max(0, (widths[widths.length - 1]?.at ?? 0) - start);
    const still = left === 0 || matchMedia('(prefers-reduced-motion: reduce)').matches;
    /** Runs `track` on `on`, starting from where it is now, mid-growth or not. */
    const grow = <T extends { at: number }>(on: HTMLElement, now: Keyframe, track: readonly T[], look: (step: T) => Keyframe) => {
      const end = track.slice(-1).map(look);
      const coming = track.filter((step) => step.at > start);
      const steps = coming.map((step) => ({ ...look(step), offset: Math.min(1, (step.at - start) / left) }));
      return on.animate(still ? end : [{ ...now, offset: 0 }, ...steps, ...end], {
        duration: still ? 0 : left,
        fill: 'forwards',
      });
    };
    const up = new DOMMatrix(getComputedStyle(page).transform).m42;
    const moved = (y: number) => ({ transform: `translateY(${y}px)` });
    const runs = [
      grow(el, { width: `${el.offsetWidth}px` }, widths, (w) => ({ width: `${w.width}px` })),
      grow(el, { height: `${el.offsetHeight}px` }, heights, (h) => ({ height: `${h.height}px` })),
      grow(page, moved(up), heights, (h) => moved(-h.y)),
    ];
    // Held until the next stretch has read where this one got to.
    return () => {
      for (const run of runs) {
        run.commitStyles();
        run.cancel();
      }
    };
  }, [text]);

  return (
    <div ref={frame} className="spoken-words">
      <p aria-label={text}>
        {words.map((word, i) => (
          <span key={i} aria-hidden>
            <span
              className="typed-word"
              style={{ '--at': `${waits.current[i]}ms`, '--ms': `${typed.current[i].ms}ms` } as CSSProperties}
            >
              <span>{word}</span>
            </span>{' '}
          </span>
        ))}
      </p>
    </div>
  );
}
