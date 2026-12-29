// How cells divide: mitosis makes two alike, meiosis makes four that differ.
// One and the same cell is drawn small and still for each phase, and large and
// moving.
import type { MoreOf } from '../../kinds';
import { wrap } from '../lines';
import { type At, type Pen, Sheet, type Tone } from '../press';
import { along, beads, drift, during, mix, noise, onto, ring, TAU } from './shapes';
import { meant, note } from './tags';

/** One arm pair of a chromosome: a rod that bends at its middle. */
interface Rod { long: number; side: -1 | 1; tone: Tone; /** The colour of its lower end, once pieces were swapped. */ tip?: Tone; spread?: number; /** Arms that trail behind when it is pulled. */ trail?: number }
function rod(put: (x: number, y: number, size: number, tone: Tone, i: number) => void, x: number, y: number, k: number, { long, side, tone, tip = tone, spread = 4.4, trail = 0 }: Rod): void {
  const n = Math.round(long / 5.6);
  for (let i = 0; i <= n; i++) {
    const v = (i / n) * 2 - 1;
    put(x + side * (2.6 + spread * Math.abs(v) - trail * Math.abs(v)) * k, y + ((v * long) / 2) * k * (1 - trail * 0.026), 1.02 * k, v > 0.34 ? tip : tone, i);
  }
}
const FOUR: readonly { long: number; tone: Tone; at: At }[] = [{ long: 44, tone: 'ink', at: [-0.3, -0.2] }, { long: 44, tone: 'sea', at: [0.22, 0.2] }, { long: 25, tone: 'ink', at: [0.2, -0.3] }, { long: 25, tone: 'sea', at: [-0.24, 0.3] }];

/** A cell on its way through mitosis; `k` runs from 0 (at rest) to 5 (two cells). */
function dividing(put: Pen, cx: number, cy: number, R: number, k: number, t = 0): void {
  const u = R / 92;
  const pinch = during(k, 2.9, 4.5);
  const [r, d] = [R * (1 - 0.26 * pinch), R * (0.74 * pinch + 0.12 * during(k, 4.5, 5))];
  // Two circles that grow out of one: together while they still overlap.
  const skin = r > d ? [Array.from({ length: 81 }, (_, i): At => { const a = (i / 80) * TAU; const far = d * Math.abs(Math.cos(a)) + Math.sqrt(Math.max(0, r * r - (d * Math.sin(a)) ** 2)); return [far * Math.cos(a), far * Math.sin(a)]; })] : [ring(-d, 0, r), ring(d, 0, r)];
  for (const line of skin) for (const [x, y] of beads(line, 1, Math.max(5, 7.4 * Math.sqrt(u)))) put(cx + x, cy + y, 0.8 * Math.sqrt(u), 'ink');
  const shell = 1 - during(k, 0.7, 1.4);
  if (shell > 0.05) for (const [x, y] of beads(ring(0, 0, R * 0.56), 1, 7 * Math.sqrt(u))) put(cx + x, cy + y, 0.46 * shell * Math.sqrt(u), 'soft');
  const again = during(k, 3.9, 4.6);
  const apart = R * 0.66 * during(k, 2.15, 3.1) + R * 0.1 * during(k, 3.4, 4.6);
  if (again > 0.05) for (const s of [-1, 1]) for (const [x, y] of beads(ring(s * d, 0, R * 0.42), 1, 7 * Math.sqrt(u))) put(cx + x, cy + y, 0.46 * again * Math.sqrt(u), 'soft');
  const loose = Math.max(1 - during(k, 0.1, 1), during(k, 4.1, 5));
  const line = during(k, 1.2, 2);
  const pull = during(k, 2.15, 2.6);
  const threads = during(k, 1.1, 1.8) * (1 - during(k, 3.4, 4.1));
  FOUR.forEach((c, j) => {
    const [px, py] = [mix([c.at[0] * R, c.at[1] * R], [0, (j - 1.5) * R * 0.4], line), drift(j, t, 1.6 * u)];
    for (const side of [-1, 1] as const) {
      const [x, y] = [cx + px[0] + py[0] + side * apart, cy + (px[1] + py[1]) * (1 - 0.35 * during(k, 2.4, 3.2))];
      if (threads > 0.05) { const pole: At = [cx + side * R * 0.9, cy]; for (let i = 0; i <= 8; i++) { const [a, b] = mix(pole, [x, y], i / 9); put(a, b, 0.3 * threads * Math.sqrt(u), 'soft'); } }
      rod((ax, ay, size, tone, i) => {
        // At rest a chromosome lies loose in its nucleus, as a cloud of threads.
        const [q, w] = [noise(i + j * 17, side + 3) * TAU, Math.sqrt(noise(i + j * 23, side + 7))];
        const middle = k < 2.5 ? 0 : side * d;
        const reach = (k < 2.5 ? 0.46 : 0.32) * R * w;
        const [mx, my] = mix([ax, ay], [cx + middle + reach * Math.cos(q + t * 0.1), cy + reach * Math.sin(q + t * 0.1)], loose);
        put(mx, my, size * (1 - 0.32 * loose), tone);
      }, x, y, u, { long: c.long, side, tone: c.tone, trail: pull * 19, spread: 5 });
    }
  });
}

const PHASES = [['Interphase', 'DNA is copied', 0], ['Prophase', 'Chromosomes appear', 1.05], ['Metaphase', 'They line up', 2.05], ['Anaphase', 'Halves are pulled apart', 2.95], ['Telophase', 'Two nuclei, then two cells', 4.42]] as const;
export function mitosis(s: MoreOf<'mitosis'>): Sheet {
  const sheet = new Sheet();
  const lit = s.mark === '' ? '' : meant(s.mark, PHASES.map((p) => p[0]), '');
  const [colW, low] = [148, 186];
  const x = (i: number) => (i - 2) * colW;
  const LOOP = 15;
  /** Rests a little in every phase; a still picture shows the pulling apart. */
  const phase = (t: number) => { const q = (((t - 0.6) / LOOP + 0.555) % 1) * 5.6; return Math.min(5, Math.floor(q) + during(q % 1, 0.25, 1)); };
  sheet.part(() => sheet.live([-160, -100, 160, 100], (t, put) => dividing(put, 0, 0, 96, phase(t), t)));
  PHASES.forEach(([name, what, k], i) => sheet.part(() => {
    dividing(onto(sheet), x(i), low, 45, k);
    sheet.text(x(i), low + 66, name, { size: 16, weight: name === lit ? 720 : 640, tone: name === lit ? 'sea' : 'ink' });
    if (s.labels) note(sheet, x(i), low + 88, what);
  }));
  // Dots under the phase that the large cell is in.
  sheet.part(() => sheet.live([-2 * colW - 40, low + 48, 2 * colW + 40, low + 56], (t, put) => { const i = Math.min(4, Math.floor(phase(t) + 0.45)); for (let d = -28; d <= 28; d += 8) put(x(i) + d, low + 52, 0.8, 'sea'); }));
  return sheet;
}

export function meiosis(s: MoreOf<'meiosis'>): Sheet {
  const sheet = new Sheet();
  const cell = (x: number, y: number, r: number) => { sheet.row(ring(x, y, r), { size: 0.72, every: 7 }); };
  const [first, second, third]: [At, At[], At[]] = [[0, 0], [[-150, 146], [150, 146]], [[-232, 306], [-82, 306], [82, 306], [232, 306]]];
  /** Chromosomes of one cell, swaying a little. */
  const inside = (at: At, r: number, k: number, seed: number, rods: readonly (Rod & { at: At })[]) => sheet.live([at[0] - r, at[1] - r, at[0] + r, at[1] + r], (t, put) => {
    rods.forEach((q, i) => { const [dx, dy] = drift(seed + Math.floor(i / 2), t, 1.8); rod((x, y, size, tone) => put(x, y, size, tone), at[0] + q.at[0] + dx, at[1] + q.at[1] + dy, k, q); });
  });
  const pair = (tone: Tone, long: number, at: At, tips: readonly [Tone, Tone] = [tone, tone]): (Rod & { at: At })[] => ([-1, 1] as const).map((side, i) => ({ long, side, tone, tip: tips[i], at }));
  sheet.part(() => {
    cell(...first, 62);
    // The partners lie side by side; the ends that touch have changed places.
    inside(first, 60, 1, 1, [...pair('ink', 46, [-26, -8], ['ink', 'sea']), ...pair('sea', 46, [-6, -8], ['ink', 'sea']), ...pair('ink', 26, [26, 10]), ...pair('sea', 26, [44, 10])]);
    sheet.text(84, -10, 'Partners swap pieces', { size: 16, weight: 640, anchor: 'start' });
    if (s.labels) sheet.text(84, 12, 'one cell, two of every chromosome', { size: 13, tone: 'soft', anchor: 'start' });
  });
  const down = (a: At, ra: number, b: At, rb: number) => { const way = along([a, b]); const long = Math.hypot(b[0] - a[0], b[1] - a[1]); return [way((ra + 9) / long), way(1 - (rb + 10) / long)]; };
  sheet.part(() => { for (const b of second) sheet.row(down(first, 62, b, 50), { size: 0.5, tone: 'sea', arrow: true }); });
  sheet.part(() => {
    cell(...second[0], 50); cell(...second[1], 50);
    inside(second[0], 48, 0.94, 5, [...pair('ink', 46, [-14, 0], ['ink', 'sea']), ...pair('sea', 26, [18, 4])]);
    inside(second[1], 48, 0.94, 7, [...pair('sea', 46, [-14, 0], ['ink', 'sea']), ...pair('ink', 26, [18, 4])]);
    sheet.lines(0, 140, wrap('Partners part', 90, 16, 2, 640), { size: 16, weight: 640 });
  });
  sheet.part(() => third.forEach((b, i) => sheet.row(down(second[i < 2 ? 0 : 1], 50, b, 40), { size: 0.5, tone: 'sea', arrow: true })));
  sheet.part(() => {
    third.forEach((p) => cell(...p, 40));
    const one = (tone: Tone, tip: Tone, small: Tone): (Rod & { at: At })[] => [{ long: 46, side: 1, tone, tip, at: [-14, 0], spread: 5 }, { long: 26, side: 1, tone: small, at: [10, 4], spread: 4 }];
    [one('ink', 'ink', 'sea'), one('ink', 'sea', 'sea'), one('sea', 'ink', 'ink'), one('sea', 'sea', 'ink')].forEach((rods, i) => inside(third[i], 38, 0.92, 9 + i, rods));
    sheet.text(0, 378, 'Halves part: four cells, all different', { size: 16, weight: 640 });
    if (s.labels) sheet.text(0, 400, 'each has one of every chromosome: egg cells or sperm', { size: 13, tone: 'soft' });
  });
  return sheet;
}
