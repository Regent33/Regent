// Several series at once: stacked, side by side, as areas, and what changed.
// A series is told apart by tone and by how large its dots are, never by a new colour.
import type { MoreOf } from '../kinds';
import { niceStep } from '../figureLayout';
import { number, through, width, wrap } from './lines';
import { type At, Sheet, type Tone } from './press';

export const SHADES: readonly { tone: Tone; size: number }[] = [{ tone: 'sea', size: 0.94 }, { tone: 'ink', size: 0.86 }, { tone: 'sea', size: 0.46 }, { tone: 'ink', size: 0.44 }, { tone: 'soft', size: 0.28 }, { tone: 'soft', size: 0.66 }];
export const shade = (i: number) => SHADES[i % SHADES.length];

/** The names of the series, each with a sample of its dots. */
export function legend(sheet: Sheet, names: readonly string[], x: number, y: number): void {
  sheet.part(() => {
    for (const [i, name] of names.entries()) {
      const { tone, size } = shade(i);
      for (const [a, b] of [[0, -4], [8, -4], [0, 4], [8, 4]] as const) sheet.dot(x + a, y + b, size, tone);
      sheet.text(x + 22, y, name, { size: 15, weight: 600, anchor: 'start' });
      x += width(name, 15, 600) + 58;
    }
  });
}
const legendWide = (names: readonly string[]) => names.reduce((a, n) => a + width(n, 15, 600) + 58, -36);

interface Ground { W: number; H: number; y: (v: number) => number; slot: number }
/** The floor with the names of the columns, and quiet lines with round numbers. */
function ground(sheet: Sheet, columns: readonly string[], low: number, top: number, unit: string): Ground {
  const [W, H] = [Math.max(420, Math.min(660, columns.length * 86)), 280];
  const y = (v: number) => H - ((v - low) / (top - low || 1)) * H;
  const slot = W / columns.length;
  sheet.part(() => {
    const step = niceStep(top - low, 4);
    for (let v = Math.ceil(low / step) * step; v <= top + 1e-9; v += step) {
      sheet.row([[0, y(v)], [W, y(v)]], { size: Math.abs(v) < step / 2 ? 0.34 : 0.16, tone: 'soft', every: 10 });
      sheet.text(-14, y(v), number(v), { size: 13, tone: 'soft', anchor: 'end' });
    }
    columns.forEach((c, i) => sheet.lines((i + 0.5) * slot, H + 24, wrap(c, slot - 4, 14, 2), { size: 14, tone: 'soft' }));
    if (unit !== '') sheet.text(-14, -26, unit, { size: 13, tone: 'soft', anchor: 'start' });
  });
  return { W, H, y, slot };
}
const at = (values: readonly number[], i: number) => values[i] ?? 0;

export function stacked(s: MoreOf<'stacked'>): Sheet {
  const sheet = new Sheet();
  const sums = s.columns.map((_, i) => s.series.reduce((a, r) => a + Math.max(0, at(r.values, i)), 0));
  const g = ground(sheet, s.columns, 0, Math.max(...sums, 1e-9) * 1.06, s.unit);
  s.columns.forEach((_, i) => sheet.part(() => {
    let base = 0;
    const [l, r] = [(i + 0.5) * g.slot - Math.min(26, g.slot * 0.34), (i + 0.5) * g.slot + Math.min(26, g.slot * 0.34)];
    s.series.forEach((row, k) => {
      const v = Math.max(0, at(row.values, i));
      sheet.field([l, g.y(base + v) + 5, r, g.y(base) - 3], () => shade(k).size, shade(k).tone);
      base += v;
    });
    sheet.text((l + r) / 2, g.y(sums[i]) - 14, number(sums[i]), { size: 15, weight: 640 });
  }));
  legend(sheet, s.series.map((r) => r.name), (g.W - legendWide(s.series.map((r) => r.name))) / 2, g.H + 66);
  return sheet;
}

export function grouped(s: MoreOf<'grouped'>): Sheet {
  const sheet = new Sheet();
  const all = s.series.flatMap((r) => r.values);
  const [low, top] = [Math.min(0, ...all), Math.max(...all, 1e-9) * 1.08];
  const g = ground(sheet, s.columns, low, top, s.unit);
  const w = Math.max(10, Math.min(34, (g.slot * 0.78) / s.series.length));
  s.columns.forEach((_, i) => sheet.part(() => s.series.forEach((row, k) => {
    const [v, l] = [at(row.values, i), (i + 0.5) * g.slot + (k - s.series.length / 2) * w];
    sheet.field([l + 2, Math.min(g.y(v), g.y(0)) + 3, l + w - 3, Math.max(g.y(v), g.y(0)) - 3], () => shade(k).size, shade(k).tone);
    if (w >= 24) sheet.text(l + w / 2, v < 0 ? g.y(v) + 14 : g.y(v) - 12, number(v), { size: 13, weight: 600 });
  })));
  legend(sheet, s.series.map((r) => r.name), (g.W - legendWide(s.series.map((r) => r.name))) / 2, g.H + 66);
  return sheet;
}

export function areas(s: MoreOf<'areas'>): Sheet {
  const sheet = new Sheet();
  const sums = s.columns.map((_, i) => s.series.reduce((a, r) => a + Math.max(0, at(r.values, i)), 0));
  const g = ground(sheet, s.columns, 0, Math.max(...sums, 1e-9) * 1.06, s.unit);
  const base = s.columns.map(() => 0);
  s.series.forEach((row, k) => sheet.part(() => {
    const low = through(base.map((b, i): At => [(i + 0.5) * g.slot, g.y(b)]));
    base.forEach((b, i) => (base[i] = b + Math.max(0, at(row.values, i))));
    const high = through(base.map((b, i): At => [(i + 0.5) * g.slot, g.y(b)]));
    const height = (line: readonly At[], x: number) => { const j = Math.max(1, line.findIndex((p) => p[0] >= x)); const [a, b] = [line[j - 1], line[j] ?? line[line.length - 1]]; return a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0] || 1); };
    if (s.columns.length < 2) return;
    sheet.field([0.5 * g.slot, 0, g.W - 0.5 * g.slot, g.H], (x, y) => (y > height(high, x) + 5 && y < height(low, x) - 3 ? shade(k).size * 0.8 : 0), shade(k).tone);
    sheet.row(high, { size: 0.6, tone: shade(k).tone, every: 7, flow: true });
  }));
  legend(sheet, s.series.map((r) => r.name), (g.W - legendWide(s.series.map((r) => r.name))) / 2, g.H + 66);
  return sheet;
}

/** From a start to a total, step by step up and down. */
export function waterfall(s: MoreOf<'waterfall'>): Sheet {
  const sheet = new Sheet();
  let sum = 0;
  const bars = s.steps.map((p) => { const from = sum; sum += p.value; return { name: p.name, from, to: sum, value: p.value }; });
  bars.push({ name: s.total, from: 0, to: sum, value: sum });
  const all = bars.flatMap((b) => [b.from, b.to]);
  const g = ground(sheet, bars.map((b) => b.name), Math.min(0, ...all), Math.max(...all, 1e-9) * 1.1, s.unit);
  bars.forEach((b, i) => sheet.part(() => {
    const x = (i + 0.5) * g.slot;
    const half = Math.min(28, g.slot * 0.36);
    const last = i === bars.length - 1;
    const [t, u] = [Math.min(g.y(b.from), g.y(b.to)), Math.max(g.y(b.from), g.y(b.to))];
    sheet.field([x - half, t + 3, x + half, Math.max(u - 3, t + 8)], () => (last ? 0.94 : b.value < 0 ? 0.36 : 0.86), last ? 'sea' : 'ink');
    sheet.text(x, t - 14, `${!last && b.value > 0 && i > 0 ? '+' : ''}${number(b.value)}`, { size: 15, weight: 640 });
    if (!last) sheet.row([[x + half + 4, g.y(b.to)], [x + g.slot - half - 4, g.y(b.to)]], { size: 0.3, tone: 'soft', flow: true });
  }));
  return sheet;
}

export function candles(s: MoreOf<'candles'>): Sheet {
  const sheet = new Sheet();
  const [lo, hi] = [Math.min(...s.days.map((d) => d.low)), Math.max(...s.days.map((d) => d.high))];
  const air = (hi - lo || 1) * 0.06;
  const every = Math.ceil(s.days.length / 8);
  const g = ground(sheet, s.days.map((d, i) => (i % every === 0 ? d.name : '')), lo - air, hi + air, s.unit);
  s.days.forEach((d, i) => sheet.part(() => {
    const x = (i + 0.5) * g.slot;
    const up = d.close >= d.open;
    const half = Math.max(4, Math.min(12, g.slot * 0.3));
    sheet.row([[x, g.y(d.high)], [x, g.y(d.low)]], { size: 0.36, every: 6, tone: up ? 'sea' : 'ink' });
    const [t, u] = [g.y(Math.max(d.open, d.close)), g.y(Math.min(d.open, d.close))];
    for (let py = t; py <= Math.max(u, t + 4); py += 7) for (let px = -half; px <= half + 0.1; px += Math.max(4, half)) sheet.dot(x + px, py, up ? 0.92 : 0.8, up ? 'sea' : 'ink');
  }));
  const [first, last] = [s.days[0].open, s.days[s.days.length - 1].close];
  sheet.part(() => sheet.text(g.W / 2, g.H + 62, `${number(last)}, ${last >= first ? 'up' : 'down'} ${number(Math.round(Math.abs((last - first) / (first || 1)) * 1000) / 10)}%`, { size: 18, weight: 640 }));
  return sheet;
}

export function ranking(s: MoreOf<'ranking'>): Sheet {
  const sheet = new Sheet();
  const items = [...s.items].sort((a, b) => b.value - a.value);
  const [W, rowH, top] = [400, 46, Math.max(...items.map((i) => Math.abs(i.value)), 1e-9)];
  items.forEach((it, i) => sheet.part(() => {
    const y = i * rowH;
    const long = Math.max(8, (Math.abs(it.value) / top) * W);
    sheet.lines(-18, y, wrap(it.name, 190, 17, 2, 620), { size: 17, weight: 620, anchor: 'end' }, 1.05);
    // The dots run toward the end of the bar, larger and larger.
    for (let x = 4; x <= long; x += 8) for (const dy of [-8, 0, 8]) sheet.dot(x, y + dy, 0.36 + 0.58 * (x / long), i === 0 ? 'sea' : 'ink', dy === 0 ? x : -1, long);
    sheet.text(long + 18, y, `${number(it.value)}${i === 0 && s.unit !== '' ? ` ${s.unit}` : ''}`, { size: 17, weight: 650, anchor: 'start' });
  }));
  return sheet;
}

export function ranges(s: MoreOf<'ranges'>): Sheet {
  const sheet = new Sheet();
  const [lo, hi] = [Math.min(...s.items.map((i) => Math.min(i.from, i.to))), Math.max(...s.items.map((i) => Math.max(i.from, i.to)))];
  const [W, rowH] = [430, 46];
  const x = (v: number) => ((v - lo) / (hi - lo || 1)) * W;
  s.items.forEach((it, i) => sheet.part(() => {
    const y = i * rowH;
    const [a, b] = [x(it.from), x(it.to)];
    sheet.row([[-14, y], [W + 14, y]], { size: 0.14, tone: 'soft', every: 12 });
    sheet.row([[a, y], [b, y]], { size: 0.52, tone: 'sea', flow: true });
    for (const [px, tone] of [[a, 'ink'], [b, 'sea']] as const) sheet.dot(px, y, 2, tone);
    sheet.text(-34, y, it.name, { size: 16, weight: 620, anchor: 'end' });
    const near = Math.abs(a - b) < 40;
    sheet.text(a + (a <= b ? -1 : 1) * (near ? 12 : 0), y - 18, number(it.from), { size: 13, tone: 'soft', anchor: near ? (a <= b ? 'end' : 'start') : 'middle' });
    sheet.text(b + (a <= b ? 1 : -1) * (near ? 12 : 0), y - 18, number(it.to), { size: 14, weight: 640, anchor: near ? (a <= b ? 'start' : 'end') : 'middle' });
  }));
  if (s.unit !== '') sheet.part(() => sheet.text(W / 2, s.items.length * rowH - 6, s.unit, { size: 14, tone: 'soft' }));
  return sheet;
}

export function slope(s: MoreOf<'slope'>): Sheet {
  const sheet = new Sheet();
  const all = s.items.flatMap((i) => [i.a, i.b]);
  const [lo, hi] = [Math.min(...all), Math.max(...all)];
  const [W, H] = [300, Math.max(240, s.items.length * 44)];
  const y = (v: number) => H - ((v - lo) / (hi - lo || 1)) * H;
  /** Names that would lie on each other move apart. */
  const apart = (ys: number[]) => { const o = ys.map((v, i) => ({ v, i })).sort((a, b) => a.v - b.v); for (let r = 0; r < 14; r++) for (let i = 1; i < o.length; i++) { const lack = 24 - (o[i].v - o[i - 1].v); if (lack > 0) { o[i - 1].v -= lack / 2; o[i].v += lack / 2; } } const out: number[] = []; for (const e of o) out[e.i] = e.v; return out; };
  const [la, lb] = [apart(s.items.map((i) => y(i.a))), apart(s.items.map((i) => y(i.b)))];
  const wide = Math.max(...s.items.map((i) => width(number(i.a), 15, 660))) + 16;
  const best = s.items.reduce((b, it, i) => (Math.abs(it.b - it.a) > Math.abs(s.items[b].b - s.items[b].a) ? i : b), 0);
  sheet.part(() => { for (const [x, name] of [[0, s.from], [W, s.to]] as const) { sheet.text(x, -34, name, { size: 17, weight: 650 }); sheet.row([[x, -14], [x, H + 14]], { size: 0.22, tone: 'soft' }); } });
  s.items.forEach((it, i) => sheet.part(() => {
    const tone: Tone = i === best ? 'sea' : 'ink';
    sheet.row([[0, y(it.a)], [W, y(it.b)]], { size: i === best ? 0.72 : 0.4, tone, flow: true });
    sheet.dot(0, y(it.a), 1.6, tone);
    sheet.dot(W, y(it.b), 1.6, tone);
    sheet.text(-18, la[i], number(it.a), { size: 15, weight: i === best ? 660 : 560, anchor: 'end' });
    sheet.text(-18 - wide, la[i], it.name, { size: 15, weight: i === best ? 660 : 560, tone: i === best ? 'ink' : 'soft', anchor: 'end' });
    sheet.text(W + 18, lb[i], `${number(it.b)}${s.unit === '' ? '' : ` ${s.unit}`}`, { size: 15, weight: i === best ? 660 : 560, anchor: 'start' });
  }));
  return sheet;
}
