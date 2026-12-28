'use client';
// A portrait as a still picture, in dots of the text colour around it.
import { useEffect, useRef } from 'react';
import { isDark, onThemeChange } from '@/shared/state/theme';
import { COLS, dotSizes, PORTRAITS, ROWS, type Who } from './portrait';

function draw(canvas: HTMLCanvasElement, ink: boolean, who: Who): void {
  const d = devicePixelRatio || 1;
  const [w, h] = [Math.round(canvas.clientWidth * d), Math.round(canvas.clientHeight * d)];
  // Drawn once and left: without the graphics card it is there with its card,
  // also on a cold start.
  const g = canvas.getContext('2d', { willReadFrequently: true });
  if (w === 0 || g === null) return;
  [canvas.width, canvas.height] = [w, h];
  const { eyes, pupil } = PORTRAITS[who];
  const size = dotSizes(PORTRAITS[who], ink);
  const step = w / COLS;
  g.fillStyle = getComputedStyle(canvas).color;
  for (let j = 0; j < ROWS; j++) {
    for (let i = 0; i < COLS; i++) {
      // Looking at you, a little to the right: a slit for each eye.
      const seeing = eyes.some(([x, y]) => Math.hypot((i - x - 1.6) / 1.7, (j - y + 0.4) / 3.6) < pupil);
      const dot = seeing ? (ink ? 15 : 0) : size(i, j);
      if (dot === 0) continue;
      g.beginPath();
      g.arc((i + 0.5) * step, (j + 0.5) * step, (dot / 15) * step * 0.5625, 0, 7);
      g.fill();
    }
  }
}

/** On a dark card, or with `onPaper` on the page itself: dark dots by day. */
export function Bust({ className = '', onPaper = false, who = 'him' }: { className?: string; onPaper?: boolean; who?: Who }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const el = canvas.current;
    if (el === null) return undefined;
    const show = () => draw(el, onPaper && !isDark(), who);
    const sized = new ResizeObserver(show);
    sized.observe(el);
    // The page wears the new theme a moment after the news of it.
    const themed = onThemeChange(() => requestAnimationFrame(show));
    return () => {
      sized.disconnect();
      themed();
    };
  }, [onPaper, who]);
  return <canvas ref={canvas} aria-hidden className={`aspect-[112/105] ${className}`} />;
}
