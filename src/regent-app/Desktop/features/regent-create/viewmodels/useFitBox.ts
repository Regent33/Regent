'use client';
// The room a preview frame has: the measured box's content size. The stage and
// its loading skeleton both size their frame from it, so the frame lands where
// the skeleton was and the page does not jump.
import { useLayoutEffect, useRef, useState } from 'react';
import { fitScale } from '@/features/regent-create/domain/preview';

export interface FitBox {
  readonly box: React.RefObject<HTMLDivElement | null>;
  /** How much a `width` x `height` page shrinks to fit the box. */
  readonly scaleFor: (width: number, height: number) => number;
}

export function useFitBox(): FitBox {
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState({ width: 0, height: 0 });
  // Measured before the first paint as well as on every resize: until then the
  // box reads 0 x 0, which fits as 1:1, and the frame flashed at full size.
  useLayoutEffect(() => {
    const el = box.current;
    if (el === null) return;
    const measure = () => {
      const css = getComputedStyle(el);
      const pad = (a: string, b: string) => Number.parseFloat(a) + Number.parseFloat(b);
      setRoom({
        width: el.clientWidth - pad(css.paddingLeft, css.paddingRight),
        height: el.clientHeight - pad(css.paddingTop, css.paddingBottom),
      });
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return { box, scaleFor: (width, height) => fitScale(room.width, room.height, width, height) };
}
