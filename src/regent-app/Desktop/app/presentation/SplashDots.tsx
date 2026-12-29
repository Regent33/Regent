'use client';
// Draws the dots of the startup screen (splashField.ts) and tells them what
// Regent does: his eyes and his glasses are read off the screen each frame, so
// the dots keep up however quickly he peeks.
import { type RefObject, useEffect, useRef } from 'react';
import { dot, RING_S, type Ring } from './splashField';

const GAP = 24;
/** The glasses touch down 30% and 66% into their bounce (peek-bounce, app/brand.css). */
const LANDINGS: readonly Ring[] = [{ at: 0.27, force: 1 }, { at: 0.59, force: 0.55 }];

/** How far an element has been moved by its animation, in px. */
const moved = (el: Element | null | undefined) =>
  el === null || el === undefined ? new DOMMatrixReadOnly() : new DOMMatrixReadOnly(getComputedStyle(el).transform);

export function SplashDots({ stage, leaving, still }: {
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
    const pen = el?.getContext('2d');
    const him = stage.current;
    if (el === null || pen === null || pen === undefined || him === null) return undefined;
    const ink = getComputedStyle(el).color;
    const [pupil, shades] = [him.querySelector('.peek-look'), him.querySelector('.peek-slide')];
    const began = performance.now();
    let rings = [...LANDINGS];
    let [gaze, near, last, down, left] = [0, 0, began, false, false];
    let pointer: [number, number] | undefined;
    let frame = 0;

    const draw = (now: number) => {
      const time = (now - began) / 1000;
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;
      if (!still) {
        gaze += (Math.sign(Math.round(moved(pupil).m41)) - gaze) * (1 - Math.exp(-dt * 9));
        near += ((pointer === undefined ? 0 : 1) - near) * (1 - Math.exp(-dt * 8));
        // The glasses come back up: a small wave.
        const slid = moved(shades).m42;
        if (down && slid < 6) rings.push({ at: time, force: 0.42 });
        down = slid > 20 || (down && slid >= 6);
        if (out.current && !left) rings.push({ at: time, force: 1 });
        left = out.current;
        rings = rings.filter(({ at }) => time - at < RING_S);
      }
      const [w, h, dpr] = [el.clientWidth, el.clientHeight, devicePixelRatio || 1];
      const [wide, high] = [Math.round(w * dpr), Math.round(h * dpr)];
      if (el.width !== wide || el.height !== high) [el.width, el.height] = [wide, high];
      pen.setTransform(dpr, 0, 0, dpr, 0, 0);
      pen.clearRect(0, 0, w, h);
      const box = him.getBoundingClientRect();
      const scene = { time: still ? 0 : time, x: box.x + box.width / 2, y: box.y + box.height / 2, gaze, rings: still ? [] : rings, pointer, near };
      pen.fillStyle = ink;
      pen.beginPath();
      for (let gy = (h % GAP) / 2; gy < h + GAP; gy += GAP) {
        for (let gx = (w % GAP) / 2; gx < w + GAP; gx += GAP) {
          const [x, y, r] = dot(gx, gy, scene);
          if (r < 0.15) continue;
          pen.moveTo(x + r, y);
          pen.arc(x, y, r, 0, 7);
        }
      }
      pen.fill();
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
  }, [stage, still]);

  return <canvas ref={canvas} aria-hidden className="absolute inset-0 size-full text-text-primary" />;
}
