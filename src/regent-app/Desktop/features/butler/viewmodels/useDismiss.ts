'use client';
// A popover's way out: Escape or a press outside closes it. Escape also puts
// focus back on what opened it (a press elsewhere keeps the focus where the
// owner just put it). Escape is taken before anything else hears it, so it
// closes the popover and does not also leave the call.
import { type RefObject, useEffect } from 'react';

type Doc = Pick<Document, 'addEventListener' | 'removeEventListener'>;

/** The listeners, split from the hook so they can be driven without a DOM. */
export function attachDismiss(
  doc: Doc,
  within: RefObject<HTMLElement | null>,
  onClose: () => void,
  returnFocusTo: () => HTMLElement | null | undefined,
): () => void {
  const onKey = (event: KeyboardEvent) => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    onClose();
    returnFocusTo()?.focus();
  };
  const onPress = (event: PointerEvent) => {
    if (!within.current?.contains(event.target as Node)) onClose();
  };
  doc.addEventListener('keydown', onKey, true);
  doc.addEventListener('pointerdown', onPress, true);
  return () => {
    doc.removeEventListener('keydown', onKey, true);
    doc.removeEventListener('pointerdown', onPress, true);
  };
}

export function useDismiss(
  open: boolean,
  within: RefObject<HTMLElement | null>,
  onClose: () => void,
  returnFocusTo: () => HTMLElement | null | undefined,
): void {
  useEffect(() => {
    if (open) return attachDismiss(document, within, onClose, returnFocusTo);
  }, [open, within, onClose, returnFocusTo]);
}
