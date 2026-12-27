// What the dots behind a page can show: plain paper everywhere, paper that
// keeps to the margins of a conversation, or a face.
import { clear, fade, portrait } from './face';
import { PAPER_RADIUS, paperStep, type Grid, type Page, type Picture, type Words } from './grid';

export type PictureName = 'paper' | 'margins' | 'face' | 'none';

/** How far the paper takes to come back: from words on the page, and from what is said on a call. */
const [NEAR, FAR] = [112, 210];

/** Beside a conversation the paper fades away toward the words, and out again
 * toward the input bar. The fade is long and its line wanders a little, so no
 * column of dots ever ends in a row. */
function margin(x: number, y: number, middle: number, { width, height }: Grid): number {
  const edge = Math.max(x > 0 ? width - middle : middle, 470);
  const start = 318 + 26 * Math.sin(y / 118 + (x > 0 ? 2 : 0)) + 14 * Math.sin(y / 47 + 1);
  const k = Math.min(1, Math.max(0, (Math.abs(x) - start) / Math.min(edge - 300, 330)));
  const down = Math.min(1, Math.max(0, (height - y) / 150));
  return k * k * (3 - 2 * k) * (0.35 + 0.65 * down);
}

/** How much paper is left this near to words. It comes back over `reach` px and
 * its line wanders, so nothing looks like a box cut out around them. */
function hush(x: number, y: number, boxes: readonly Words[], reach: number): number {
  let near = Infinity;
  for (const [l, t, r, b] of boxes) near = Math.min(near, Math.hypot(Math.max(l - x, 0, x - r), Math.max(t - y, 0, y - b)));
  const wander = 0.095 * Math.sin(x / 71 + y / 163) + 0.075 * Math.sin(y / 53 - x / 211) - 0.06;
  const k = Math.min(1, Math.max(0, near / reach + wander));
  return k * k * (3 - 2 * k);
}

export function picture(name: PictureName, grid: Grid, ink: boolean, { words = [], said = [], faceTop, who, middle = grid.width / 2 }: Page = {}): Picture {
  const { cols, rows, pitch } = grid;
  const radii = new Float32Array(cols * rows);
  const base = { grid, radii, ink, color: ink ? ([0.09, 0.1, 0.1] as const) : ([0.925, 0.914, 0.882] as const) };
  if (name === 'none') return base;
  const center = cols >> 1;
  const every = paperStep(grid);
  for (let j = 0; j < rows; j++) {
    for (let i = 0; i < cols; i++) {
      if ((i - center) % every !== 0 || (rows - j) % every !== 3 % every) continue;
      const [x, y] = [grid.left + (i + 0.5) * pitch, grid.top + (j + 0.5) * pitch];
      const size = name === 'margins' ? margin(x - middle, y, middle, grid) : 1;
      radii[j * cols + i] = PAPER_RADIUS * size * hush(x, y, words, NEAR) * hush(x, y, said, FAR);
    }
  }
  if (name === 'face') {
    return said.reduce(fade, words.reduce(clear, portrait(base, faceTop, middle, who)));
  }
  return base;
}
