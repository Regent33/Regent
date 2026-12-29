'use client';
// The highlight that glides to the hovered item of a menu, after
// ScreenForge's dropdown highlight (a near-critically damped spring). Put it
// first inside a positioned menu whose items are `relative` buttons without
// their own hover fill. It appears in place on the first item and only glides
// between items after that. Motion: `menu-glide` in app/popups.css.
import { useEffect, useRef } from 'react';

export function MenuGlide() {
  const ref = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const glide = ref.current;
    const menu = glide?.parentElement;
    if (!glide || !menu) return;
    const hide = () => {
      glide.dataset.on = '';
    };
    const move = (e: Event) => {
      const item = (e.target as Element).closest('button:not(:disabled)');
      if (!(item instanceof HTMLElement) || !menu.contains(item)) return hide();
      // Shown in place from nothing; it glides only from one item to the next.
      glide.dataset.jump = glide.dataset.on === '1' ? '' : '1';
      glide.style.transform = `translateY(${item.offsetTop}px)`;
      glide.style.height = `${item.offsetHeight}px`;
      glide.dataset.on = '1';
    };
    menu.addEventListener('pointerover', move);
    menu.addEventListener('pointerleave', hide);
    return () => {
      menu.removeEventListener('pointerover', move);
      menu.removeEventListener('pointerleave', hide);
    };
  }, []);
  return <span ref={ref} aria-hidden className="menu-glide pointer-events-none absolute inset-x-1 top-0 rounded bg-hover" />;
}
