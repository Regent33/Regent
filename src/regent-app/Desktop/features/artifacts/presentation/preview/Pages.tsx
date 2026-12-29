'use client';
// Pages under each other, as wide as they fit, with the bar that turns and
// zooms them. Only those near the window are drawn, so a book of a thousand
// pages costs no more than a letter.
import { type ReactNode, type RefObject, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { GUTTER, useZoom } from '../../viewmodels/useZoom';
import { ZoomBar } from './ZoomBar';

export interface Size {
  readonly width: number;
  readonly height: number;
}

// ponytail: every page is an element with its own watcher; draw only a window of
// them if somebody really reads past this one. The bar still says how many there are.
const MOST = 5000;

/** The paper a page is on, with the look of a sheet that lies on the desk. */
export const LEAF = 'rounded-[3px] bg-(--leaf) text-(--leaf-ink) shadow-[0_0_0_1px_var(--stroke-tertiary),var(--shadow-thumb)]';

function Page({
  box,
  size,
  width,
  label,
  children,
}: {
  box: RefObject<HTMLDivElement | null>;
  size: Size;
  width: number;
  label: string;
  children: () => ReactNode;
}) {
  const leaf = useRef<HTMLDivElement>(null);
  const [near, setNear] = useState(false);
  useEffect(() => {
    const watch = new IntersectionObserver(([entry]) => setNear(entry!.isIntersecting), { root: box.current, rootMargin: '80% 0px' });
    watch.observe(leaf.current!);
    return () => watch.disconnect();
  }, [box]);
  return (
    <div
      ref={leaf}
      role="group"
      aria-label={label}
      className={`relative mx-auto mb-4 overflow-hidden ${LEAF}`}
      style={{ width, height: (width * size.height) / size.width }}
    >
      {near && width > 0 && children()}
    </div>
  );
}

export function Pages({
  count,
  natural,
  sizeOf,
  slides = false,
  children,
}: {
  count: number;
  /** How wide a page is on paper, in px. */
  natural: number;
  sizeOf: (i: number) => Size;
  /** They are called slides. */
  slides?: boolean;
  children: (i: number, width: number) => ReactNode;
}) {
  const s = t().artifacts;
  const first = slides ? sizeOf(0) : undefined;
  const zoom = useZoom(natural, first && first.height / first.width);
  const [now, setNow] = useState(0);
  const name = slides ? s.slide : s.page;
  const leaves = () => zoom.box.current?.firstElementChild?.children;
  const look = () => {
    const [box, all] = [zoom.box.current, leaves()];
    if (box === null || all === undefined) return;
    // The page that crosses the upper third is the one being read.
    const line = box.scrollTop + box.clientHeight / 3;
    let [low, high] = [0, all.length - 1];
    while (low < high) {
      const middle = Math.ceil((low + high) / 2);
      if ((all[middle] as HTMLElement).offsetTop <= line) low = middle;
      else high = middle - 1;
    }
    setNow(low);
  };
  const go = (i: number) => {
    const [box, leaf] = [zoom.box.current, leaves()?.[i] as HTMLElement | undefined];
    if (box !== null && leaf !== undefined) box.scrollTop = leaf.offsetTop - GUTTER;
  };
  return (
    <div className="relative min-h-0 flex-1">
      <div
        ref={zoom.box}
        tabIndex={0}
        role="region"
        aria-label={slides ? s.slides : s.pages}
        onScroll={look}
        onKeyDown={zoom.onKeyDown}
        className="h-full overflow-auto bg-well -outline-offset-2 [scrollbar-gutter:stable]"
      >
        <div className="relative w-max min-w-full px-6 pt-6 pb-14">
          {Array.from({ length: Math.min(count, MOST) }, (_, i) => (
            <Page key={i} box={zoom.box} size={sizeOf(i)} width={zoom.width} label={name(i + 1, count)}>
              {() => children(i, zoom.width)}
            </Page>
          ))}
        </div>
      </div>
      <ZoomBar
        zoom={zoom}
        pages={{
          text: name(now + 1, count),
          ...(now > 0 ? { back: () => go(now - 1) } : {}),
          ...(now < Math.min(count, MOST) - 1 ? { next: () => go(now + 1) } : {}),
        }}
      />
    </div>
  );
}
