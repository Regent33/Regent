// What several have in common (circles that overlap) and how they compare in
// many ways at once (a profile).
import { plate, width, wrap } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

const TAU = 2 * Math.PI;

/** Two or three circles and what they share: where they overlap, dots add up. */
export function venn({ sets, shared }: { sets: { name: string; items?: string[] }[]; shared?: string }): Sheet {
  const sheet = new Sheet();
  const three = sets.length > 2;
  const r = three ? 158 : 178;
  const mid: At[] = three
    ? [
        [0, -96],
        [-104, 84],
        [104, 84],
      ]
    : [
        [-112, 0],
        [112, 0],
      ];
  const inside = (x: number, y: number, k: number) => Math.hypot(x - mid[k][0], y - mid[k][1]) < r;
  sets.slice(0, 3).forEach((set, k) => {
    sheet.part(() => {
      const [cx, cy] = mid[k];
      sheet.field(
        [cx - r, cy - r, cx + r, cy + r],
        (x, y) => {
          const d = r - Math.hypot(x - cx, y - cy);
          const more = mid.filter((_, o) => inside(x, y, o)).length;
          if (d < 0 || more !== 1) return 0;
          return 0.16 + 0.62 * (1 - clamp(d / 46)) ** 1.6;
        },
        k === 0 ? 'ink' : 'ink',
      );
      const out: At = three ? [cx * 1.62, k === 0 ? cy - 36 : cy + 46] : [cx * 1.5, 0];
      const lines = [...wrap(set.name, 132, 18, 2, 640)];
      const items = (set.items ?? []).slice(0, 3).flatMap((t) => wrap(t, 132, 14, 2));
      const tall = lines.length * 22 + items.length * 18;
      let y = out[1] - tall / 2 + 10;
      for (const l of lines) {
        sheet.text(out[0], y, l, { size: 18, weight: 640 });
        y += 22;
      }
      for (const l of items) {
        sheet.text(out[0], y, l, { size: 14, tone: 'soft' });
        y += 18;
      }
    });
  });
  sheet.part(() => {
    sheet.field(
      [-r - 120, -r - 120, r + 120, r + 120],
      (x, y) => {
        const more = mid.filter((_, o) => inside(x, y, o)).length;
        return more < 2 ? 0 : more === 2 && three ? 0.6 : 0.92;
      },
      'sea',
    );
    if (shared !== undefined) {
      const lines = wrap(shared, three ? 92 : 112, 16, 4, 640);
      const [w, h] = [Math.max(...lines.map((l) => width(l, 16, 640))) + 26, lines.length * 20 + 18];
      const cy = three ? 22 : 0;
      sheet.mark(plate(-w / 2, cy - h / 2, w, h, Math.min(18, h / 2)), 'paper');
      sheet.lines(0, cy, lines, { size: 16, weight: 640, clear: false });
    }
  });
  return sheet;
}

/** A profile on three to eight scales from 0 to 10, one or two of them. */
export function radar({ axes, series, max = 10 }: { axes: string[]; series: { name: string; values: number[] }[]; max?: number }): Sheet {
  const sheet = new Sheet();
  const R = 190;
  const n = axes.length;
  const spoke = (i: number, k: number): At => [R * k * Math.sin((TAU * i) / n), -R * k * Math.cos((TAU * i) / n)];
  sheet.part(() => {
    for (const k of [0.34, 0.67, 1])
      for (let i = 0; i < n; i++) sheet.row([spoke(i, k), spoke((i + 1) % n, k)], { size: k === 1 ? 0.26 : 0.18, tone: 'soft' });
    axes.forEach((a, i) => {
      const [x, y] = spoke(i, 1.12);
      const lines = wrap(a, 140, 16, 2, 600);
      sheet.lines(x, y + (y < -10 ? -8 : y > 10 ? 8 : 0), lines, {
        size: 16,
        weight: 600,
        anchor: Math.abs(x) < 20 ? 'middle' : x > 0 ? 'start' : 'end',
      });
    });
  });
  series.slice(0, 2).forEach((s, k) => {
    const shape = axes.map((_, i) => spoke(i, clamp((s.values[i] ?? 0) / max)));
    const inShape = (x: number, y: number) => {
      let hit = false;
      for (let i = 0, j = n - 1; i < n; j = i++) {
        const [a, b] = [shape[i], shape[j]];
        if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) hit = !hit;
      }
      return hit;
    };
    const tone: Tone = k === 0 ? 'sea' : 'ink';
    sheet.part(() => {
      if (k === 0) sheet.field([-R, -R, R, R], (x, y) => (inShape(x, y) ? 0.2 + 0.42 * (Math.hypot(x, y) / R) : 0), tone);
      shape.forEach((p, i) => sheet.row([p, shape[(i + 1) % n]], { size: 0.6, tone, every: 7 }));
      for (const p of shape) sheet.dot(p[0], p[1], 1.5, tone);
      if (series.length > 1) {
        const x = k === 0 ? -20 : 20;
        sheet.dot(x, R + 62, 1.5, tone);
        sheet.text(x + (k === 0 ? -12 : 12), R + 62, s.name, { size: 15, anchor: k === 0 ? 'end' : 'start' });
      }
    });
  });
  return sheet;
}
