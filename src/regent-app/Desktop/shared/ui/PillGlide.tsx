'use client';
// The highlight behind a row of pills: tap another and it glides there, its
// front edge ahead of its back edge, so it stretches on the way. Put it in a
// `relative` row; the picked pill has no fill of its own. It appears in place
// the first time. With `children`, the same row in the picked colours, it lies
// on top and shows only them inside it. Motion: `pill-glide` in app/popups.css.
import { type ReactNode, useLayoutEffect, useRef } from 'react';

const PICKED =
  ':checked + *, [data-picked], [aria-pressed="true"], [aria-selected="true"], [aria-current]:not([aria-current="false"])';

/** The picked pill. The last one: a window opened over a page is where you are. */
export function pickedIn(row: HTMLElement) {
  const last = [...row.querySelectorAll<HTMLElement>(PICKED)].at(-1);
  return last?.closest<HTMLElement>('[data-picked]') ?? last;
}

/** Where `item` lies in `row`. Not the shown place, which a pop-up's own opening shrinks. */
export function placeIn(row: HTMLElement, item: HTMLElement) {
  let [x, y] = [0, 0];
  for (let at: HTMLElement | null = item; at !== null && at !== row; at = at.offsetParent as HTMLElement | null) {
    x += at.offsetLeft;
    y += at.offsetTop;
  }
  return { x, y };
}

/** `on`: what is picked; the highlight goes there when it changes. */
export function PillGlide({ on, className, children }: { on: unknown; className: string; children?: ReactNode }) {
  const ref = useRef<HTMLSpanElement>(null);
  const ink = children !== undefined;
  useLayoutEffect(() => {
    const pill = ref.current;
    const row = pill?.parentElement;
    if (!pill || !row) return;
    const item = pickedIn(row);
    if (item === undefined) {
      pill.dataset.on = '';
      return;
    }
    const put = (glides: boolean) => {
      const { x, y } = placeIn(row, item);
      const now = getComputedStyle(pill);
      const at = (side: string) => Number.parseFloat(now.getPropertyValue(`--pill-${side}`));
      pill.dataset.back = x < at('left') ? '1' : '';
      pill.dataset.up = y < at('top') ? '1' : '';
      pill.dataset.glides = glides ? '1' : '';
      const [wide, high] = ink ? [pill.offsetWidth, pill.offsetHeight] : [row.clientWidth, row.clientHeight];
      const to = { left: x, top: y, right: wide - x - item.offsetWidth, bottom: high - y - item.offsetHeight };
      for (const [side, px] of Object.entries(to)) pill.style.setProperty(`--pill-${side}`, `${px}px`);
    };
    put(pill.dataset.on === '1');
    pill.dataset.on = '1';
    // Another size of the row or the words: it stays on its pill, in place.
    let first = true;
    const sizes = new ResizeObserver(() => {
      if (!first) put(false);
      first = false;
    });
    sizes.observe(row);
    sizes.observe(item);
    return () => sizes.disconnect();
  }, [on, ink]);
  return (
    <span ref={ref} aria-hidden data-ink={ink || undefined} className={`pill-glide pointer-events-none absolute ${className}`}>
      {children}
    </span>
  );
}
