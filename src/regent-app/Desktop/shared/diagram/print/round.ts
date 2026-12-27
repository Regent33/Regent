// Round ones: a cycle, shares of a whole, and one number on its arc.
import { number, outside, width, wrap } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

const TAU = 2 * Math.PI;

/** Tones for parts of a whole, each unlike its neighbours without any colour but teal. */
export const TONES: readonly (readonly [number, Tone])[] = [
  [1, 'sea'],
  [0.92, 'ink'],
  [0.5, 'sea'],
  [0.62, 'ink'],
  [0.72, 'sea'],
  [0.34, 'ink'],
  [0.3, 'sea'],
  [0.2, 'ink'],
];

/** Steps on a ring. Its dots swell toward each next step, so you see which way it turns. */
export function cycle(labels: readonly string[]): Sheet {
  const sheet = new Sheet();
  const n = labels.length;
  const cards = labels.map((l) => {
    const lines = wrap(l, 150, 18);
    return { lines, w: Math.max(...lines.map((x) => width(x, 18))) + 40, h: lines.length * 22 + 24 };
  });
  const wide = Math.max(...cards.map((c) => c.w));
  const [rx, ry] = [Math.max(190, wide * (n > 4 ? 1.12 : 0.95)) + Math.max(0, n - 6) * 34, 140 + Math.max(0, n - 4) * 26];
  const at = (k: number): At => [rx * Math.sin((TAU * k) / n), -ry * Math.cos((TAU * k) / n)];
  const boxes = cards.map((c, i) => ({ ...c, x: at(i)[0], y: at(i)[1], r: Math.min(c.h / 2, 24) }));
  sheet.part(() => sheet.field([-rx, -ry, rx, ry], (x, y) => 0.36 * clamp(1 - Math.hypot(x / rx, y / ry) / 0.62) ** 0.8, 'sea'));
  boxes.forEach((b, i) => {
    sheet.part(() => {
      const next = boxes[(i + 1) % n];
      for (const side of [-9, 0, 9]) {
        const long = (Math.hypot(rx, ry) * TAU) / n / 1.35;
        const many = Math.round(long / 9);
        for (let k = 0; k <= many; k++) {
          const t = i + k / many;
          const [x, y] = at(t);
          const turn = (TAU * t) / n;
          const [nx, ny] = [Math.sin(turn), -Math.cos(turn)];
          const [px, py] = [x + nx * side, y + ny * side];
          if (outside(px, py, b.x, b.y, b.w, b.h, b.r) < 14 || outside(px, py, next.x, next.y, next.w, next.h, next.r) < 14) continue;
          const s = k / many;
          sheet.dot(px, py, side === 0 ? 0.2 + 0.72 * s : Math.max(0, 0.9 * s - 0.28), 'sea', side === 0 ? long * s : -1, long);
        }
      }
      sheet.chip(b.x, b.y, b.w, b.h, { r: b.r, ...(i === 0 ? { fill: 'ink' as Tone } : {}) });
      sheet.lines(b.x, b.y, b.lines, { size: 18, tone: i === 0 ? 'paper' : 'ink', clear: false, weight: 600 });
    });
  });
  return sheet;
}

/** Shares of a whole, as a ring of dots; the largest one's number in its middle. */
export function pie(slices: readonly { name: string; value: number }[]): Sheet {
  const sheet = new Sheet();
  const all = slices.reduce((a, s) => a + s.value, 0) || 1;
  const [r0, r1] = [100, 186];
  let from = 0;
  const arcs = slices.map((s) => {
    const a = { ...s, from, to: (from += s.value / all) };
    return a;
  });
  const top = arcs.reduce((a, b) => (b.value > a.value ? b : a));
  const beside: { x: number; y: number; right: boolean; arc: (typeof arcs)[number]; i: number }[] = [];
  arcs.forEach((arc, i) => {
    const mid = TAU * ((arc.from + arc.to) / 2);
    beside.push({ x: Math.sin(mid) * (r1 + 34), y: -Math.cos(mid) * (r1 + 34), right: Math.sin(mid) >= -0.001, arc, i });
  });
  // Names beside each other keep their distance.
  for (const side of [true, false]) {
    const list = beside.filter((b) => b.right === side).sort((a, b) => a.y - b.y);
    for (let round = 0; round < 40; round++)
      for (let k = 1; k < list.length; k++) {
        const close = 46 - (list[k].y - list[k - 1].y);
        if (close > 0) {
          list[k].y += close / 2;
          list[k - 1].y -= close / 2;
        }
      }
  }
  beside.forEach(({ x, y, right, arc, i }) => {
    sheet.part(() => {
      const [strong, tone] = TONES[i % TONES.length];
      sheet.field(
        [-r1, -r1, r1, r1],
        (px, py) => {
          const r = Math.hypot(px, py);
          if (r < r0 || r > r1) return 0;
          const k = (Math.atan2(px, -py) / TAU + 1) % 1;
          const gap = slices.length > 1 ? 7 / (TAU * r) : 0;
          if (k < arc.from + gap || k > arc.to - gap) return 0;
          // Soft at its inner edge.
          return strong * clamp((r - r0 + 10) / 34);
        },
        tone,
      );
      const mid = TAU * ((arc.from + arc.to) / 2);
      const lx = right ? Math.max(x, 60) + 26 : Math.min(x, -60) - 26;
      sheet.row(
        [
          [Math.sin(mid) * (r1 + 12), -Math.cos(mid) * (r1 + 12)],
          [lx + (right ? -10 : 10), y],
        ],
        { size: 0.26, tone: 'soft' },
      );
      const lines = wrap(arc.name, 170, 17, 2, 620);
      const anchor = right ? 'start' : 'end';
      lines.forEach((l, k) => sheet.text(lx, y - 10 - (lines.length - 1 - k) * 20, l, { anchor, weight: 620 }));
      sheet.text(lx, y + 11, `${number((arc.value / all) * 100)}%`, { anchor, size: 15, tone: 'soft' });
    });
  });
  sheet.part(() => {
    sheet.text(0, -8, `${Math.round((top.value / all) * 100)}%`, { size: 46, weight: 700 });
    sheet.lines(0, 42, wrap(top.name, 130, 15, 2), { size: 15, tone: 'soft' });
  });
  return sheet;
}

/** One number on its way to full. */
export function gauge({ value, max = 100, unit = '%', label }: { value: number; max?: number; unit?: string; label?: string }): Sheet {
  const sheet = new Sheet();
  const [r0, r1, open] = [178, 226, 0.7];
  const part = clamp(value / max);
  const ring = (hit: (k: number) => number, tone: Tone) =>
    sheet.field(
      [-r1, -r1, r1, r1],
      (x, y) => {
        const r = Math.hypot(x, y);
        const k = Math.atan2(x, -y) / TAU / open + 0.5;
        if (r < r0 || r > r1 || k < 0 || k > 1) return 0;
        return hit(k) * clamp((r1 - r) / 12 + 0.5) * clamp((r - r0) / 12 + 0.5);
      },
      tone,
    );
  sheet.part(() => ring((k) => (k > part + 0.012 ? 0.24 : 0), 'ink'));
  sheet.part(() => ring((k) => (k <= part ? 0.32 + 0.66 * (part === 0 ? 0 : k / part) : 0), 'sea'));
  sheet.part(() => {
    sheet.text(0, -6, `${number(value)}${unit.length <= 2 ? unit : ''}`, { size: 78, weight: 700 });
    if (unit.length > 2) sheet.text(0, 54, unit, { size: 17, tone: 'soft' });
    if (label !== undefined) sheet.lines(0, r1 - 40, wrap(label, 230, 18, 2, 600), { size: 18, weight: 600 });
  });
  return sheet;
}
