'use client';
// A pop-up that stands before everything else has the keyboard to itself: the
// focus starts inside it, Tab goes round in it, and whatever had the focus
// before gets it back when it closes.
import { type RefObject, useEffect } from 'react';

const TAKES_FOCUS =
  'a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex="-1"])';

/** A group of radio buttons is one stop for Tab, whichever of them is on. */
const group = (el: Element | null | undefined) => (el instanceof HTMLInputElement && el.type === 'radio' ? el.name : el);

export function useModalFocus(card: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const el = card.current;
    if (el === null) return undefined;
    const before = document.activeElement;
    if (!el.contains(before)) {
      el.tabIndex = -1;
      (el.querySelector<HTMLElement>('[data-autofocus]') ?? el).focus({ preventScroll: true });
    }
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Tab') return;
      const stops = [...el.querySelectorAll<HTMLElement>(TAKES_FOCUS)].filter((stop) => stop.checkVisibility());
      const [first, last] = [stops[0], stops.at(-1)];
      const at = document.activeElement;
      const edge = group(at) === group(e.shiftKey ? first : last) || (e.shiftKey && at === el);
      const next = edge ? (e.shiftKey ? last : first) : undefined;
      if (next === undefined && stops.length > 0) return;
      e.preventDefault();
      next?.focus();
    };
    el.addEventListener('keydown', onKey);
    return () => {
      el.removeEventListener('keydown', onKey);
      // Unless closing it sent the focus somewhere else.
      const lost = document.activeElement === document.body || el.contains(document.activeElement);
      if (lost && before instanceof HTMLElement && before.isConnected) before.focus({ preventScroll: true });
    };
  }, [card]);
}
