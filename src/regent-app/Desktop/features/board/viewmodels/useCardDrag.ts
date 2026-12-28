'use client';
// Carrying a card to another column with the mouse. The browser's own drag and
// drop is not there in the App's window (it takes dropped files itself), so the
// card follows the pointer. Without a mouse: open the card, "Move to". A card
// held still starts picking several (`hold`).
import { type PointerEvent, useCallback, useEffect, useRef, useState } from 'react';
import { type Card, COLUMNS, type Column } from '../domain/cards';

/** How far, in px, a press may wander and still be a press. */
const PRESS_PX = 6;
/** How long a card is held before it is picked. */
const HOLD_MS = 450;

export interface Carrying {
  readonly id: string;
  readonly over?: Column;
}

/** The column under the pointer: the elements say so (`data-column`). */
function columnAt(x: number, y: number): Column | undefined {
  for (const el of document.elementsFromPoint(x, y)) {
    const name = (el as HTMLElement).dataset?.column;
    if (name !== undefined) return COLUMNS.find((column) => column === name);
  }
  return undefined;
}

export function useCardDrag(put: (card: Card, column: Column) => void, hold: (card: Card) => void) {
  const [carrying, setCarrying] = useState<Carrying>();
  /** The click that ends a drag or a hold opens nothing. */
  const dragged = useRef(false);
  const stop = useRef<() => void>(undefined);
  useEffect(() => () => stop.current?.(), []);

  const onPointerDown = useCallback(
    (e: PointerEvent<HTMLElement>, card: Card) => {
      dragged.current = false;
      if (e.button !== 0) return;
      const tile = e.currentTarget;
      const from = { x: e.clientX, y: e.clientY };
      // A finger scrolls, and a card somebody works on stays: both only pick.
      const carries = e.pointerType !== 'touch' && !card.running;
      let over: Column | undefined;
      let moving = false;
      const move = (at: globalThis.PointerEvent) => {
        const [dx, dy] = [at.clientX - from.x, at.clientY - from.y];
        if (!moving && Math.hypot(dx, dy) < PRESS_PX) return;
        window.clearTimeout(held);
        if (!carries) return end();
        const now = columnAt(at.clientX, at.clientY);
        if (!moving || now !== over) setCarrying({ id: card.id, over: now });
        moving = true;
        dragged.current = true;
        over = now;
        tile.style.translate = `${dx}px ${dy}px`;
      };
      const end = () => {
        stop.current = undefined;
        window.clearTimeout(held);
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', drop);
        window.removeEventListener('pointercancel', end);
        window.removeEventListener('keydown', escape, true);
        tile.style.translate = '';
        setCarrying(undefined);
      };
      const drop = () => {
        end();
        if (moving && over !== undefined && over !== card.status) put(card, over);
      };
      const escape = (press: KeyboardEvent) => {
        if (press.key !== 'Escape') return;
        press.stopPropagation();
        end();
      };
      stop.current = end;
      const held = window.setTimeout(() => {
        end();
        dragged.current = true;
        hold(card);
      }, HOLD_MS);
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', drop);
      window.addEventListener('pointercancel', end);
      window.addEventListener('keydown', escape, true);
    },
    [put, hold],
  );

  return { carrying, onPointerDown, wasDragged: () => dragged.current };
}
