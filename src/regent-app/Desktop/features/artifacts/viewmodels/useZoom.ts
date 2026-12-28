'use client';
// How wide a page is drawn: it fits its box at first, and goes up and down in
// steps from there. The place you were reading stays where it was.
import { type KeyboardEvent, type RefObject, useLayoutEffect, useRef, useState } from 'react';

const STEPS = [0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4];
const FIT = 2;
/** The room at both sides of the page. */
export const GUTTER = 24;
/** What the bar at the bottom covers. */
const BAR = 56;
/** A small page is not blown up without end in a big window. */
const MOST = 1.5;

export interface Zoom {
  readonly box: RefObject<HTMLDivElement | null>;
  /** In px; 0 until the box is measured. */
  readonly width: number;
  /** Against its real size: 1 is as on paper. */
  readonly scale: number;
  readonly in?: () => void;
  readonly out?: () => void;
  readonly fit: () => void;
  /** `+`, `-` and `0` on the box. */
  readonly onKeyDown: (e: KeyboardEvent) => void;
}

/** `natural`: how wide the page is on paper, in px. `whole`: its height for each
 *  px of width, for a page that is seen as a whole, like a slide. */
export function useZoom(natural: number, whole?: number): Zoom {
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState(0);
  const [step, setStep] = useState(FIT);
  useLayoutEffect(() => {
    const el = box.current;
    if (el === null) return undefined;
    const measure = () => {
      const tallest = whole === undefined ? Number.POSITIVE_INFINITY : (el.clientHeight - GUTTER - BAR) / whole;
      setRoom(Math.max(0, Math.min(el.clientWidth - 2 * GUTTER, tallest)));
    };
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    return () => watch.disconnect();
  }, [whole]);
  const width = Math.round(Math.min(room, natural * MOST) * STEPS[step]!);
  const before = useRef(0);
  useLayoutEffect(() => {
    const el = box.current;
    if (el !== null && before.current > 0) {
      const by = width / before.current;
      el.scrollTop *= by;
      // Sideways it grows from the middle.
      el.scrollLeft = (el.scrollLeft + el.clientWidth / 2) * by - el.clientWidth / 2;
    }
    before.current = width;
  }, [width]);
  const go = (by: number) => (STEPS[step + by] === undefined ? undefined : () => setStep(step + by));
  const [closer, further] = [go(1), go(-1)];
  const fit = () => setStep(FIT);
  return {
    box,
    width,
    scale: width / natural,
    fit,
    ...(closer === undefined ? {} : { in: closer }),
    ...(further === undefined ? {} : { out: further }),
    onKeyDown: (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      const act = e.key === '+' || e.key === '=' ? closer : e.key === '-' ? further : e.key === '0' ? fit : undefined;
      if (act === undefined) return;
      e.preventDefault();
      act();
    },
  };
}
