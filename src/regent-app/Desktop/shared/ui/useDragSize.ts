'use client';
// Drag-to-resize for the panel and its inner split. A pointer-events drag is
// the whole implementation — no splitter dependency, and `setPointerCapture`
// means the drag survives the pointer leaving the 4px handle.
import { useCallback, useEffect, useRef, useState } from 'react';

/** `size` in px, clamped to [min, max]; a `max` that depends on the room there
 * is at that moment is a function. When the window shrinks, the style of what
 * is sized caps it (PANEL_MAX, --chats), and the size you chose comes back
 * later. `direction: -1` when dragging the
 * LEFT edge of a right-hand panel (moving left must grow it) — or the TOP edge
 * of a bottom panel, where moving up must grow it. `axis: 'y'` for a horizontal
 * handle: one parameter rather than a near-identical second hook, since the only
 * differences are which coordinate is read and which cursor is shown. */
export function useDragSize(
  initial: number,
  min: number,
  max: number | (() => number),
  direction: 1 | -1 = 1,
  axis: 'x' | 'y' = 'x',
) {
  const [size, setSize] = useState(initial);
  const start = useRef({ pointer: 0, size: 0 });
  const clamp = useCallback(
    (px: number) => Math.max(min, Math.min(typeof max === 'function' ? max() : max, px)),
    [min, max],
  );
  const cursor = axis === 'y' ? 'row-resize' : 'col-resize';
  const coordinate = useCallback(
    (e: React.PointerEvent<HTMLElement>) => (axis === 'y' ? e.clientY : e.clientX),
    [axis],
  );

  const onPointerDown = useCallback(
    (e: React.PointerEvent<HTMLElement>) => {
      e.preventDefault();
      e.currentTarget.setPointerCapture(e.pointerId);
      start.current = { pointer: coordinate(e), size: clamp(size) };
      // Without this the drag doubles as a text drag-select: the pointer
      // sweeps across the chat and file tree and highlights everything it
      // crosses. Cleared on pointer-up below.
      document.body.style.userSelect = 'none';
      document.body.style.cursor = cursor;
    },
    [size, clamp, coordinate, cursor],
  );

  const onPointerMove = useCallback(
    (e: React.PointerEvent<HTMLElement>) => {
      if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
      const delta = (coordinate(e) - start.current.pointer) * direction;
      setSize(clamp(start.current.size + delta));
    },
    [clamp, coordinate, direction],
  );

  const onPointerUp = useCallback((e: React.PointerEvent<HTMLElement>) => {
    e.currentTarget.releasePointerCapture(e.pointerId);
    document.body.style.userSelect = '';
    document.body.style.cursor = '';
  }, []);

  // A drag interrupted by unmount (panel closed mid-drag) must not strand the
  // page unselectable.
  useEffect(
    () => () => {
      document.body.style.userSelect = '';
      document.body.style.cursor = '';
    },
    [],
  );


  return { size, setSize, handleProps: { onPointerDown, onPointerMove, onPointerUp } };
}
