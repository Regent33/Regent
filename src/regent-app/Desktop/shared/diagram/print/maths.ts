// School maths: fractions, a number line, and working lined up on its sign.
import { bezier, circle, number, width, wrap } from './lines';
import { clamp, Sheet, type Tone } from './press';

const TAU = 2 * Math.PI;

export function fraction({
  fractions,
  ops,
  shape,
}: {
  fractions: { num: number; den: number; label?: string }[];
  ops: string[];
  shape: 'bar' | 'circle';
}): Sheet {
  const sheet = new Sheet();
  const written = (x: number, y: number, f: { num: number; den: number }, size = 24) => {
    sheet.text(x, y - size * 0.68, String(f.num), { size, weight: 650 });
    for (let k = -2; k <= 2; k++) sheet.dot(x + k * 6, y, 0.5);
    sheet.text(x, y + size * 0.72, String(f.den), { size, weight: 650 });
  };
  const sign = (s: string) => (s === '-' ? '−' : s);
  // A whole is as large in one fraction as in the next, or they can't be compared.
  const most = Math.max(...fractions.map((f) => Math.ceil(f.num / f.den)), 1);
  if (shape === 'bar') {
    const W = 560;
    fractions.forEach((f, i) =>
      sheet.part(() => {
        const y = i * 116;
        const wholes = Math.max(1, Math.ceil(f.num / f.den));
        const each = (W - (most - 1) * 24) / most;
        if (i > 0 && ops[i - 1]) sheet.text(-54, y - 58, sign(ops[i - 1]), { size: 26, weight: 640, tone: 'soft' });
        written(-54, y, f);
        for (let w = 0; w < wholes; w++)
          sheet.field([w * (each + 24), y - 28, w * (each + 24) + each, y + 28], (x, py) => {
            const k = ((x - w * (each + 24)) / each) * f.den;
            const cell = Math.min(f.den - 1, Math.floor(k));
            const near = Math.min(k - cell, cell + 1 - k) * (each / f.den);
            if (near < 5 && f.den > 1) return 0;
            return w * f.den + cell < f.num ? [0.94 * clamp((30 - Math.abs(py - y)) / 6 + 0.4), 'sea'] : [0.22, 'ink'];
          });
        if (f.label !== undefined) sheet.text(0, y + 48, f.label, { size: 15, tone: 'soft', anchor: 'start' });
      }),
    );
    return sheet;
  }
  const r = most > 1 ? 58 : 88;
  const slot = Math.max(246, most * (2 * r + 10) + 60);
  fractions.forEach((f, i) =>
    sheet.part(() => {
      const wholes = Math.max(1, Math.ceil(f.num / f.den));
      for (let w = 0; w < wholes; w++) {
        const cx = Math.round((i * slot + (w - (wholes - 1) / 2) * (2 * r + 10)) / 8) * 8;
        sheet.field([cx - r, -r, cx + r, r], (x, y) => {
          const d = Math.hypot(x - cx, y);
          if (d > r) return 0;
          const k = ((Math.atan2(x - cx, -y) / TAU + 1) % 1) * f.den;
          const cell = Math.min(f.den - 1, Math.floor(k));
          if (f.den > 1 && (Math.min(k - cell, cell + 1 - k) / f.den) * TAU * d < 4.5) return 0;
          return w * f.den + cell < f.num ? [0.94, 'sea'] : [0.22, 'ink'];
        });
      }
      if (i > 0 && ops[i - 1]) sheet.text((i - 0.5) * slot, 0, sign(ops[i - 1]), { size: 42, weight: 600 });
      written(i * slot, 144, f, 26);
      if (f.label !== undefined) sheet.lines(i * slot, 200, wrap(f.label, slot - 30, 15, 2), { size: 15, tone: 'soft' });
    }),
  );
  return sheet;
}

export interface Line {
  from: number;
  to: number;
  step: number;
  points: { value: number; label?: string }[];
  intervals: { from: number | null; to: number | null; closedFrom: boolean; closedTo: boolean; label?: string }[];
  hops: { from: number; to: number; label?: string }[];
}

export function numberLine(l: Line): Sheet {
  const sheet = new Sheet();
  const W = 760;
  const x = (v: number) => ((v - l.from) / (l.to - l.from || 1)) * W;
  sheet.part(() => {
    sheet.row(
      [
        [-34, 0],
        [W + 40, 0],
      ],
      { size: 0.36, arrow: true },
    );
    const many = Math.floor((l.to - l.from) / l.step + 1e-6);
    const every = Math.ceil((many + 1) / 14);
    for (let i = 0; i <= many; i++) {
      const v = l.from + i * l.step;
      sheet.dot(x(v), 0, 0.95);
      sheet.dot(x(v), 8, 0.5);
      sheet.dot(x(v), -8, 0.5);
      if (i % every === 0) sheet.text(x(v), 34, number(v), { size: 16, tone: 'soft' });
    }
  });
  l.intervals.forEach((s, i) =>
    sheet.part(() => {
      const [a, b] = [s.from === null ? -34 : x(s.from), s.to === null ? W + 34 : x(s.to)];
      for (const off of [-8, 0, 8])
        sheet.row(
          [
            [a, off],
            [b, off],
          ],
          { size: off === 0 ? 1 : 0.62, tone: 'sea' },
        );
      for (const [v, closed] of [
        [s.from, s.closedFrom],
        [s.to, s.closedTo],
      ] as const) {
        if (v === null) continue;
        sheet.mark(circle(x(v), 0, 13.5), 'sea', [x(v) - 14, -14, x(v) + 14, 14]);
        if (!closed) sheet.mark(circle(x(v), 0, 8.5), 'paper');
      }
      if (s.label !== undefined) sheet.text((a + b) / 2, -34 - (i % 2) * 24, s.label, { size: 17, weight: 620 });
    }),
  );
  l.hops.forEach((h, i) =>
    sheet.part(() => {
      const [a, b] = [x(h.from), x(h.to)];
      const high = Math.min(120, 44 + Math.abs(b - a) * 0.22);
      sheet.row(bezier([a, -16], [a, -16 - high], [b, -16 - high], [b, -18]), { arrow: true, tone: 'sea', size: 0.5 });
      // What it changes, when nobody named it.
      const change = Math.round((h.to - h.from) * 1e6) / 1e6;
      sheet.text((a + b) / 2, -30 - high * 0.78 - (i % 2) * 4, h.label ?? `${change > 0 ? '+' : ''}${change}`.replace('-', '−'), { size: 18, weight: 640 });
    }),
  );
  l.points.forEach((p) =>
    sheet.part(() => {
      sheet.disc(x(p.value), 0, 15, { tone: 'ink', soft: 6 });
      if (p.label !== undefined) sheet.lines(x(p.value), -36, wrap(p.label, 130, 16, 2, 620), { size: 16, weight: 620 });
    }),
  );
  return sheet;
}

/** Worked on a board: lined up on the sign, the move beside it, the answer in teal. */
export function steps(list: readonly { expr: string; note?: string }[]): Sheet {
  const sheet = new Sheet();
  const cut = list.map((s) => {
    const m = /(<=|>=|≤|≥|=|<|>)/.exec(s.expr);
    return m ? ([s.expr.slice(0, m.index).trim(), m[0], s.expr.slice(m.index + m[0].length).trim()] as const) : undefined;
  });
  const size = 27;
  const right = Math.max(...list.map((s, i) => (cut[i] ? width(cut[i][2], size, 620) : width(s.expr, size, 620) / 2)));
  const leftW = Math.max(...list.map((s, i) => (cut[i] ? width(cut[i][0], size, 620) : width(s.expr, size, 620) / 2)));
  list.forEach((s, i) =>
    sheet.part(() => {
      const y = i * 66;
      const last = i === list.length - 1;
      const tone: Tone = last ? 'sea' : 'ink';
      const rail = -leftW - 66;
      if (last) sheet.chip((right - leftW) / 2, y, leftW + right + 60, 50, { tone: 'sea', reach: 26, strong: 0.6 });
      sheet.disc(rail, y, last ? 14 : 8, { tone, soft: 5 });
      if (!last)
        sheet.row(
          [
            [rail, y + 18],
            [rail, y + 46],
          ],
          { size: 0.3, tone: 'soft' },
        );
      const c = cut[i];
      if (c === undefined) sheet.text(0, y, s.expr, { size, weight: 620 });
      else {
        sheet.text(-16, y, c[0], { size, weight: 620, anchor: 'end', clear: false });
        sheet.text(0, y, c[1], { size, weight: 620, clear: false });
        sheet.text(16, y, c[2], { size, weight: 620, anchor: 'start', clear: false });
      }
      if (s.note !== undefined) sheet.lines(right + 74, y, wrap(s.note, 220, 15, 2), { size: 15, tone: 'soft', anchor: 'start' }, 1.2);
    }),
  );
  return sheet;
}
