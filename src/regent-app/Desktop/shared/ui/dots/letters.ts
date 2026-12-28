'use client';
// REGENT under the pointer: the solid letters open into the dots everything
// else here is printed with, on the paper's own grid, and close behind it.
// Drawn as gaps in the paper's colour over the word, so the letters keep their
// own colours, their shine and their sharp edges.
import { gridFor } from './grid';

/** How far from the pointer the last letter dots have closed, in px. */
const REACH = 125;

/** Returns how to take it off again. */
export function letters(mark: HTMLElement, paper: HTMLElement): () => void {
  const canvas = mark.appendChild(document.createElement('canvas'));
  canvas.ariaHidden = 'true';
  const g = canvas.getContext('2d')!;
  let to: readonly [number, number] | undefined;
  let [x, y, near, last, frame] = [0, 0, 0, 0, 0];

  const draw = (time: number) => {
    frame = 0;
    const dt = Math.min(50, time - (last || time - 16));
    last = time;
    const toward = (from: number, goal: number, ms: number) => goal + (from - goal) * Math.exp(-dt / ms);
    near = toward(near, to === undefined ? 0 : 1, to === undefined ? 170 : 110);
    if (to !== undefined) [x, y] = [toward(x, to[0], 45), toward(y, to[1], 45)];
    const dpr = devicePixelRatio || 1;
    const [w, h] = [Math.round(canvas.clientWidth * dpr), Math.round(canvas.clientHeight * dpr)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, w, h);
    if (to === undefined && near < 0.01) return void (last = 0);

    const { pitch, left, top } = gridFor(paper.clientWidth, paper.clientHeight, dpr);
    const [a, b] = [canvas.getBoundingClientRect(), paper.getBoundingClientRect()];
    const [x0, y0] = [b.left - a.left + left + pitch / 2, b.top - a.top + top + pitch / 2];
    g.fillStyle = getComputedStyle(paper).backgroundColor;
    g.beginPath();
    g.arc(x, y, REACH, 0, 7);
    g.fill();
    // Cut the dots out again. Far from the pointer they are so big that they
    // run together, and the letter is solid.
    g.globalCompositeOperation = 'destination-out';
    g.beginPath();
    const cells = (from: number, at: number) => [Math.floor((at - REACH - from) / pitch) - 1, Math.ceil((at + REACH - from) / pitch) + 1] as const;
    const [[i0, i1], [j0, j1]] = [cells(x0, x), cells(y0, y)];
    for (let j = j0; j <= j1; j++) {
      for (let i = i0; i <= i1; i++) {
        const [cx, cy] = [x0 + i * pitch, y0 + j * pitch];
        const open = near * Math.exp(-((cx - x) ** 2 + (cy - y) ** 2) / 4600);
        const r = pitch * (0.73 - 0.41 * open);
        g.moveTo(cx + r, cy);
        g.arc(cx, cy, r, 0, 7);
      }
    }
    g.fill();
    g.globalCompositeOperation = 'source-over';
    const still = to !== undefined && near > 0.995 && Math.abs(x - to[0]) + Math.abs(y - to[1]) < 0.3;
    if (still) last = 0;
    else frame = requestAnimationFrame(draw);
  };

  const go = (at?: readonly [number, number]) => {
    if (at === undefined && to === undefined) return;
    if (at !== undefined && near < 0.02) [x, y] = at;
    to = at;
    if (frame === 0) frame = requestAnimationFrame(draw);
  };
  const off = new AbortController();
  paper.addEventListener('pointermove', (e) => {
    const b = canvas.getBoundingClientRect();
    const at = [e.clientX - b.left, e.clientY - b.top] as const;
    const over = at[0] > -REACH && at[1] > -REACH && at[0] < b.width + REACH && at[1] < b.height + REACH;
    go(b.width > 0 && over ? at : undefined);
  }, off);
  paper.addEventListener('pointerleave', () => go(), off);
  return () => {
    off.abort();
    cancelAnimationFrame(frame);
    canvas.remove();
  };
}
