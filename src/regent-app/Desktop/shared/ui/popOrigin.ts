'use client';
// Where a dialog grows from, so it springs out of whatever opened it the way a
// popover springs out of its button (app/popups.css): the press that opened
// it, or for a keyboard open the focused control. Neither (or both stale):
// the dialog's own centre, the CSS default.
import { type RefObject, useLayoutEffect } from 'react';

/** A press this recent opened the dialog; older ones are someone else's. */
const FRESH_MS = 1000;
let press: { x: number; y: number; at: number } | null = null;

if (typeof window !== 'undefined') {
  window.addEventListener('pointerdown', (e) => (press = { x: e.clientX, y: e.clientY, at: performance.now() }), true);
}

function origin(): { x: number; y: number } | null {
  if (press !== null && performance.now() - press.at < FRESH_MS) return press;
  const focused = document.activeElement;
  if (!(focused instanceof HTMLElement) || focused === document.body) return null;
  const r = focused.getBoundingClientRect();
  return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
}

/** Points `ref`'s transform-origin at what opened it, before its first paint.
 * Measured from layout (offsets), not getBoundingClientRect: the entrance
 * has already scaled the box by then. `shown` re-aims it for a dialog that
 * stays mounted and only toggles its card. */
export function usePopOrigin(ref: RefObject<HTMLElement | null>, shown: unknown = true): void {
  useLayoutEffect(() => {
    const el = ref.current;
    const at = origin();
    if (el === null || at === null) return;
    const parent = el.offsetParent?.getBoundingClientRect() ?? { left: 0, top: 0 };
    el.style.transformOrigin = `${at.x - parent.left - el.offsetLeft}px ${at.y - parent.top - el.offsetTop}px`;
  }, [ref, shown]);
}
