'use client';
// PillGlide for a list that changes the page (the sidebar, the menu of
// Settings). It looks and moves the same, the front edge ahead of the back one,
// but the graphics card moves it alone. The page behind it is being built at
// that moment, and a highlight that needs the main thread stood still for it.
//
// How it stretches without changing size: two boxes as tall as the list, one in
// the other. The outer one ends where the highlight ends, the inner one starts
// where it starts, and you see what they share. Motion: `rail-glide` in
// app/popups.css.
import { useLayoutEffect, useRef } from 'react';
import { pickedIn, placeIn } from './PillGlide';

/** `on`: what is picked; the highlight goes there when it changes. */
export function RailGlide({ on, radius, className }: { on: unknown; radius: string; className: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const box = ref.current;
    const fill = box?.firstElementChild as HTMLElement | null | undefined;
    const row = box?.parentElement;
    if (!box || !fill || !row) return;
    const item = pickedIn(row);
    if (item === undefined) {
      box.dataset.on = '';
      return;
    }
    const put = (glides: boolean) => {
      const { x, y } = placeIn(row, item);
      const tall = row.clientHeight;
      const end = y + item.offsetHeight;
      box.dataset.up = y < Number(box.dataset.at ?? 0) ? '1' : '';
      box.dataset.at = String(y);
      box.dataset.glides = glides ? '1' : '';
      Object.assign(box.style, { left: `${x}px`, width: `${item.offsetWidth}px`, height: `${tall}px`, transform: `translateY(${end - tall}px)` });
      Object.assign(fill.style, { translate: `0 ${y}px`, transform: `translateY(${tall - end}px)` });
    };
    put(box.dataset.on === '1');
    box.dataset.on = '1';
    // Another size of the list: it stays on its item, in place.
    let first = true;
    const sizes = new ResizeObserver(() => {
      if (!first) put(false);
      first = false;
    });
    sizes.observe(row);
    sizes.observe(item);
    return () => sizes.disconnect();
  }, [on]);
  return (
    <span ref={ref} aria-hidden className={`rail-glide pointer-events-none absolute top-0 overflow-hidden ${radius}`}>
      <span className={`absolute inset-0 ${radius} ${className}`} />
    </span>
  );
}
