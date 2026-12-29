// Graphs of functions: several curves at once, with marks on them, and the
// area under one, worked out.
import type { MoreOf } from '../kinds';
import { formula } from '../space/formula';
import { frame, type Frame } from './axes';
import { number } from './lines';
import { type At, Sheet, type Tone } from './press';

const read = (y: string) => formula(y.replace(/^\s*(?:y|f\(x\))\s*=/, ''))!;
const shown = (y: string) => (/^\s*(?:y|f\(x\))\s*=/.test(y) ? y : `y = ${y}`).replace(/\*/g, '·').replace(/\^2/g, '²').replace(/\^3/g, '³');
/** What the curves need of y: without the few points where they run off to infinity. */
function reach(all: readonly number[]): [number, number] {
  const v = all.filter(Number.isFinite).sort((a, b) => a - b);
  if (v.length === 0) return [-1, 1];
  const [lo, hi] = [v[Math.floor(v.length * 0.03)], v[Math.ceil(v.length * 0.97) - 1]];
  const span = hi - lo || 1;
  const [a, b] = [Math.max(v[0], lo - span * 0.6), Math.min(v[v.length - 1], hi + span * 0.6)];
  const air = (b - a || 1) * 0.08;
  return [Math.min(a - air, a > 0 && a < span ? 0 : a - air), b + air];
}
/** The parts of a curve that lie in the frame; a jump begins a new one. */
function runs(f: (x: number) => number, [x0, x1]: readonly [number, number], [y0, y1]: readonly [number, number], at: Frame): At[][] {
  const out: At[][] = [[]];
  const many = 400;
  for (let i = 0; i <= many; i++) {
    const x = x0 + ((x1 - x0) * i) / many;
    const y = f(x);
    const last = out[out.length - 1];
    if (!Number.isFinite(y) || y < y0 || y > y1) { if (last.length > 0) out.push([]); continue; }
    const p: At = [at.x(x), at.y(y)];
    if (last.length > 0 && Math.abs(p[1] - last[last.length - 1][1]) > at.h * 0.6) out.push([p]);
    else last.push(p);
  }
  return out.filter((r) => r.length > 1);
}
/** Beside the arrow of an axis there is no room for a name. */
const clearOf = (y: number, axis: number) => (Math.abs(y - axis) < 24 ? axis - 26 : y);
const samples = (f: (x: number) => number, [a, b]: readonly [number, number]) => Array.from({ length: 201 }, (_, i) => f(a + ((b - a) * i) / 200));

export function plot(s: MoreOf<'plot'>): Sheet {
  const sheet = new Sheet();
  const curves = s.curves.map((c) => { const f = read(c.y); return { ...c, f: (x: number) => f(x, 0) }; });
  const y = s.y ?? reach(curves.flatMap((c) => samples(c.f, s.x)));
  const at = frame(sheet, s.x, y, { xName: 'x', yName: 'y' });
  const tones: Tone[] = ['sea', 'ink', 'soft', 'ink'];
  curves.forEach((c, i) => sheet.part(() => {
    const all = runs(c.f, s.x, y, at);
    for (const r of all) sheet.row(r, { size: 0.86 - i * 0.12, tone: tones[i], every: i === 3 ? 13 : 7, flow: true });
    const end = all[all.length - 1]?.at(-1);
    if (end !== undefined) sheet.text(Math.max(end[0], at.w * 0.6) + 16, clearOf(Math.max(8, Math.min(at.h - 8, end[1] + (i - (curves.length - 1) / 2) * 24)), y[0] <= 0 && y[1] >= 0 ? at.y(0) : at.h), c.name ?? shown(c.y), { size: 17, weight: 630, anchor: 'start', tone: tones[i] === 'soft' ? 'soft' : 'ink' });
  }));
  for (const m of s.marks) sheet.part(() => {
    const v = m.y ?? curves[0].f(m.x);
    if (!Number.isFinite(v) || v < y[0] || v > y[1]) return;
    const [px, py] = [at.x(m.x), at.y(v)];
    sheet.dot(px, py, 1.9, 'ink');
    sheet.text(px, py - 22, m.label || `${number(m.x)} | ${number(v)}`, { size: 16, weight: 630 });
  });
  return sheet;
}

export function integral(s: MoreOf<'integral'>): Sheet {
  const sheet = new Sheet();
  const g = read(s.y);
  const f = (x: number) => g(x, 0);
  const [a, b] = [Math.min(s.from, s.to), Math.max(s.from, s.to)];
  const x = s.x ?? ([a - (b - a) * 0.35, b + (b - a) * 0.35] as const);
  const y = reach([0, ...samples(f, x)]);
  const at = frame(sheet, x, [Math.min(0, y[0]), Math.max(0, y[1])], { xName: 'x' });
  sheet.part(() => {
    sheet.field([at.x(a), 0, at.x(b), at.h], (px, py) => {
      const v = f(x[0] + (px / at.w) * (x[1] - x[0]));
      const [t, u] = [at.y(Math.max(v, 0)), at.y(Math.min(v, 0))];
      return py < t + 5 || py > u - 1 ? 0 : 0.42 + 0.2 * Math.sin((px + py) / 34);
    }, 'sea');
    for (const v of [a, b]) sheet.row([[at.x(v), at.y(0)], [at.x(v), at.y(f(v))]], { size: 0.42 });
  });
  sheet.part(() => {
    const y0: readonly [number, number] = [Math.min(0, y[0]), Math.max(0, y[1])];
    for (const r of runs(f, x, y0, at)) sheet.row(r, { size: 0.86, every: 7, flow: true });
  });
  // Simpson's rule, fine enough for four digits.
  const n = 2000;
  const area = Array.from({ length: n + 1 }, (_, i) => f(a + ((b - a) * i) / n) * (i === 0 || i === n ? 1 : i % 2 === 1 ? 4 : 2)).reduce((p, q) => p + q, 0) * ((b - a) / n / 3) * (s.to < s.from ? -1 : 1);
  sheet.part(() => {
    sheet.text(at.w / 2, at.h + 62, `Area from ${number(s.from)} to ${number(s.to)}: ${Number.isFinite(area) ? number(area) : 'not finite'}`, { size: 21, weight: 650 });
    sheet.text(at.w / 2, at.h + 90, shown(s.y), { size: 16, tone: 'soft' });
  });
  return sheet;
}
