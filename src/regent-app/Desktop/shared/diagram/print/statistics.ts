// Numbers as statistics shows them: how often, how spread, and what goes with what.
import type { MoreOf } from '../kinds';
import { frame, room } from './axes';
import { number } from './lines';
import { type At, clamp, Sheet } from './press';

const mean = (v: readonly number[]) => v.reduce((a, b) => a + b, 0) / v.length;

export function histogram(s: MoreOf<'histogram'>): Sheet {
  const sheet = new Sheet();
  const [lo, hi] = [Math.min(...s.values), Math.max(...s.values)];
  const bins = Math.round(s.bins ?? clamp(Math.ceil(Math.log2(s.values.length)) + 1, 4, 14));
  const step = (hi - lo || 1) / bins;
  const count = Array.from({ length: bins }, () => 0);
  for (const v of s.values) count[Math.min(bins - 1, Math.floor((v - lo) / step))] += 1;
  const top = Math.max(...count);
  const at = frame(sheet, [lo, lo + bins * step], [0, top * 1.12], { xName: s.unit, yName: 'How often' });
  count.forEach((c, i) => sheet.part(() => {
    const [l, r, t] = [at.x(lo + i * step) + 4, at.x(lo + (i + 1) * step) - 4, at.y(c)];
    if (c === 0) return;
    sheet.field([l, t, r, at.h - 6], (_, y) => 0.34 + 0.6 * (1 - (y - t) / (at.h - t)), c === top ? 'sea' : 'ink');
    if (bins <= 12) sheet.text((l + r) / 2, t - 14, String(c), { size: 15, weight: 640 });
  }));
  return sheet;
}

export function scatter(s: MoreOf<'scatter'>): Sheet {
  const sheet = new Sheet();
  const [xs, ys] = [s.points.map((p) => p.x), s.points.map((p) => p.y)];
  const at = frame(sheet, room(xs), room(ys), { xName: s.x, yName: s.y });
  const [mx, my] = [mean(xs), mean(ys)];
  const sxx = xs.reduce((a, x) => a + (x - mx) ** 2, 0);
  const slope = sxx === 0 ? 0 : xs.reduce((a, x, i) => a + (x - mx) * (ys[i] - my), 0) / sxx;
  if (s.trend && sxx > 0) sheet.part(() => {
    const [a, b] = [Math.min(...xs), Math.max(...xs)];
    sheet.row([a, b].map((x): At => [at.x(x), at.y(my + slope * (x - mx))]), { size: 0.5, tone: 'sea', flow: true });
  });
  s.points.forEach((p) => sheet.part(() => {
    const [x, y] = [at.x(p.x), at.y(p.y)];
    sheet.dot(x, y, s.points.length > 30 ? 1.2 : 1.7);
    if (p.label !== undefined && s.points.length <= 16) sheet.text(x + 12, y - 12, p.label, { size: 14, anchor: 'start' });
  }));
  return sheet;
}

export function bell(s: MoreOf<'bell'>): Sheet {
  const sheet = new Sheet();
  const [W, H] = [620, 270];
  const x = (v: number) => W / 2 + ((v - s.mean) / s.sd) * (W / 7.4);
  const h = (px: number) => H - 236 * Math.exp(-(((px - W / 2) / (W / 7.4)) ** 2) / 2);
  const [from, to] = s.from === undefined && s.to === undefined ? [s.mean - s.sd, s.mean + s.sd] : [s.from ?? -Infinity, s.to ?? Infinity];
  const [a, b] = [Math.max(0, x(from)), Math.min(W, x(to))];
  sheet.part(() => sheet.field([0, 0, W, H - 4], (px, py) => (py < h(px) + 6 ? 0 : 0.2), 'ink'));
  sheet.part(() => sheet.field([a, 0, b, H - 4], (px, py) => (py < h(px) + 6 ? 0 : 0.78), 'sea'));
  sheet.part(() => sheet.row(Array.from({ length: 125 }, (_, i): At => [i * 5, h(i * 5)]), { size: 0.62, every: 7, flow: true }));
  sheet.part(() => {
    for (let k = -3; k <= 3; k++) {
      sheet.dot(x(s.mean + k * s.sd), H + 8, k === 0 ? 1 : 0.6, 'soft');
      sheet.text(x(s.mean + k * s.sd), H + 28, number(s.mean + k * s.sd), { size: k === 0 ? 17 : 14, weight: k === 0 ? 650 : 500, tone: k === 0 ? 'ink' : 'soft' });
    }
    if (s.unit !== '') sheet.text(W / 2, H + 52, s.unit, { size: 15, tone: 'soft' });
  });
  sheet.part(() => {
    const share = below((to - s.mean) / s.sd) - below((from - s.mean) / s.sd);
    const mid = clamp((a + b) / 2, 60, W - 60);
    sheet.text(mid, h(mid) - 34, `${Math.round(share * 1000) / 10}%`, { size: 26, weight: 670 });
  });
  return sheet;
}
/** The share of a normal distribution that lies below z (Abramowitz and Stegun 26.2.17). */
function below(z: number): number {
  if (z === Infinity) return 1;
  if (z === -Infinity) return 0;
  const t = 1 / (1 + 0.2316419 * Math.abs(z));
  const tail = 0.3989422804 * Math.exp((-z * z) / 2) * t * (0.31938153 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
  return z > 0 ? 1 - tail : tail;
}

export function boxplot(s: MoreOf<'boxplot'>): Sheet {
  const sheet = new Sheet();
  const rowH = 86;
  const at = (v: readonly number[], q: number) => { const i = (v.length - 1) * q; const k = Math.floor(i); return v[k] + ((v[k + 1] ?? v[k]) - v[k]) * (i - k); };
  const all = s.boxes.flatMap((b) => b.values);
  const f = frame(sheet, room(all), [0, 1], { h: s.boxes.length * rowH, xName: s.unit, yTicks: false });
  s.boxes.forEach((box, i) => sheet.part(() => {
    const v = [...box.values].sort((a, b) => a - b);
    const [q1, q2, q3] = [at(v, 0.25), at(v, 0.5), at(v, 0.75)];
    const reach = 1.5 * (q3 - q1);
    const inner = v.filter((x) => x >= q1 - reach && x <= q3 + reach);
    const y = (i + 0.5) * rowH;
    const [l, r] = [f.x(inner[0]), f.x(inner[inner.length - 1])];
    sheet.row([[l, y], [f.x(q1), y]], { size: 0.42 });
    sheet.row([[f.x(q3), y], [r, y]], { size: 0.42 });
    for (const x of [l, r]) sheet.row([[x, y - 10], [x, y + 10]], { size: 0.5, every: 5 });
    sheet.field([f.x(q1), y - 20, f.x(q3), y + 20], () => 0.46, i === 0 ? 'sea' : 'ink');
    sheet.row([[f.x(q2), y - 23], [f.x(q2), y + 23]], { size: 1.05, every: 6 });
    sheet.text(f.x(q2), y - 36, number(q2), { size: 15, weight: 650 });
    for (const x of v) if (!inner.includes(x)) sheet.dot(f.x(x), y, 1.1, 'soft');
    if (box.name !== '') sheet.text(-18, y, box.name, { size: 16, weight: 620, anchor: 'end' });
  }));
  return sheet;
}
