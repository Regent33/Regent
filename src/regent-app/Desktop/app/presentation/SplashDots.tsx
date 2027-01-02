'use client';
// Draws the dots of the startup screen (splashField.ts) and tells them what
// Regent does: his eyes and his glasses are read off the screen, so the dots
// keep up however quickly he peeks.
import { type RefObject, useEffect, useRef } from 'react';
import { dot, RING_S, type Ring } from './splashField';
import { cardPaint, penPaint } from './splashPaint';

const GAP = 24;
/** So often he and the window are looked at: each look works out the whole page. */
const LOOK_MS = 50;
/** The glasses touch down 30% and 66% into their bounce (peek-bounce, app/brand.css). */
const LANDINGS: readonly Ring[] = [{ at: 0.27, force: 1 }, { at: 0.59, force: 0.55 }];

/** How far an element has been moved by its animation, in px. */
const moved = (el: Element | null | undefined) =>
  el === null || el === undefined ? new DOMMatrixReadOnly() : new DOMMatrixReadOnly(getComputedStyle(el).transform);

export function SplashDots({ stage, leaving, still: calm }: {
  stage: RefObject<HTMLElement | null>;
  /** Regent answered: one last wave as he hops out. */
  leaving: boolean;
  still: boolean;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const out = useRef(leaving);
  out.current = leaving;

  useEffect(() => {
    const el = canvas.current;
    const him = stage.current;
    if (el === null || him === null) return undefined;
    const ink = getComputedStyle(el).color;
    const card = cardPaint(el, ink);
    const paint = card ?? penPaint(el, ink);
    if (paint === undefined) return undefined;
    const still = calm || card === undefined;
    let dots = new Float32Array(0);
    const [pupil, shades] = [him.querySelector('.peek-look'), him.querySelector('.peek-slide')];
    const began = performance.now();
    let rings = [...LANDINGS];
    let [gaze, near, last, down, left] = [0, 0, began, false, false];
    let pointer: [number, number] | undefined;
    let frame = 0;
    let seen = { at: began - LOOK_MS, gaze: 0, slid: 0, x: 0, y: 0, w: 0, h: 0 };

    const draw = (now: number) => {
      const time = (now - began) / 1000;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      if (still || now - seen.at >= LOOK_MS) {
        const box = him.getBoundingClientRect();
        const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
        seen = { at: now, gaze: Math.sign(Math.round(moved(pupil).m41)), slid: moved(shades).m42, x, y, w: el.clientWidth, h: el.clientHeight };
      }
      if (!still) {
        gaze += (seen.gaze - gaze) * (1 - Math.exp(-dt * 9));
        near += ((pointer === undefined ? 0 : 1) - near) * (1 - Math.exp(-dt * 8));
        // The glasses come back up: a small wave.
        if (down && seen.slid < 6) rings.push({ at: time, force: 0.42 });
        down = seen.slid > 20 || (down && seen.slid >= 6);
        if (out.current && !left) rings.push({ at: time, force: 1 });
        left = out.current;
        rings = rings.filter(({ at }) => time - at < RING_S);
      }
      const { w, h } = seen;
      const dpr = devicePixelRatio || 1;
      const [wide, high] = [Math.round(w * dpr), Math.round(h * dpr)];
      if (el.width !== wide || el.height !== high) [el.width, el.height] = [wide, high];
      const scene = { time: still ? 0 : time, x: seen.x, y: seen.y, gaze, rings: still ? [] : rings, pointer, near };
      const most = (Math.ceil(w / GAP) + 2) * (Math.ceil(h / GAP) + 2) * 3;
      if (dots.length < most) dots = new Float32Array(most);
      let n = 0;
      for (let gy = (h % GAP) / 2; gy < h + GAP; gy += GAP) {
        for (let gx = (w % GAP) / 2; gx < w + GAP; gx += GAP) {
          const [x, y, r] = dot(gx, gy, scene);
          if (r < 0.15) continue;
          dots[n++] = x;
          dots[n++] = y;
          dots[n++] = r;
        }
      }
      paint(dots.subarray(0, n), w, h, dpr);
      if (!still) frame = requestAnimationFrame(draw);
    };
    draw(began);
    const over = (e: PointerEvent) => (pointer = [e.clientX, e.clientY]);
    const again = () => still && draw(performance.now());
    window.addEventListener('pointermove', over);
    window.addEventListener('resize', again);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener('pointermove', over);
      window.removeEventListener('resize', again);
    };
  }, [stage, calm]);

  return <canvas ref={canvas} aria-hidden className="absolute inset-0 size-full text-text-primary" />;
}
