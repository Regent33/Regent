'use client';
// Full screen for a card. The browser puts the card on top of the page; the
// App's window is asked to cover the screen too, or "full" would only mean as
// big as the window. A player's own full-screen button gets the same.
import { type RefObject, useEffect, useState } from 'react';

type Doc = Pick<Document, 'addEventListener' | 'removeEventListener' | 'fullscreenElement'>;

/** Follows full screen on and off; split from the hook to run without a DOM. */
export function attachFullScreen(
  doc: Doc,
  card: () => HTMLElement | null,
  onCard: (on: boolean) => void,
  fillScreen: (on: boolean) => void,
): () => void {
  let filled = false;
  const onChange = () => {
    const shown = doc.fullscreenElement;
    onCard(shown !== null && shown === card());
    const fill = shown !== null && card()?.contains(shown) === true;
    if (fill !== filled) fillScreen((filled = fill));
  };
  doc.addEventListener('fullscreenchange', onChange);
  return () => {
    doc.removeEventListener('fullscreenchange', onChange);
    if (filled) fillScreen(false);
  };
}

export function useFullScreen(
  card: RefObject<HTMLElement | null>,
  fillScreen: (on: boolean) => void,
): { readonly full: boolean; readonly toggle: () => void } {
  const [full, setFull] = useState(false);
  useEffect(() => attachFullScreen(document, () => card.current, setFull, fillScreen), [card, fillScreen]);
  // Refused (no click behind it, or the card is gone): it stays as it was.
  const toggle = () =>
    void (document.fullscreenElement ? document.exitFullscreen() : card.current?.requestFullscreen())?.catch(() => undefined);
  return { full, toggle };
}
