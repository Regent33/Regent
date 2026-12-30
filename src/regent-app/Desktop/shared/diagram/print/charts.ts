// Numbers: columns or a line, a funnel, so many of ten, and a map of heat.
import { number, through, wrap } from './lines';
import { type At, clamp, Sheet } from './press';

/** Columns of dots, or a line over a field of them. The largest is teal. */
export function bars(list: readonly { name: string; value: number }[], { unit, line = false }: { unit?: string; line?: boolean } = {}): Sheet {
  const sheet = new Sheet();
  const [top, low] = [Math.max(0, ...list.map((b) => b.value)), Math.min(0, ...list.map((b) => b.value))];
  const span = top - low || 1;
  const H = 260;
  const y = (v: number) => H - ((v - low) / span) * H;
  const colW = Math.max(72, Math.min(112, 860 / list.length));
  const half = Math.min(20, colW / 2 - 14);
  const best = list.reduce((b, s, i) => (Math.abs(s.value) > Math.abs(list[b].value) ? i : b), 0);
  const zero = y(0);
  const under = Math.max(zero, H) + 30;
  const name = (i: number) =>
    sheet.lines(i * colW, under + (wrap(list[i].name, colW - 8, 15, 2).length - 1) * 9, wrap(list[i].name, colW - 8, 15, 2), {
      size: 15,
      tone: 'soft',
    });
  sheet.part(() => {
    sheet.row(
      [
        [-colW / 2 + 6, zero + 5],
        [(list.length - 0.5) * colW - 6, zero + 5],
      ],
      { size: 0.22, tone: 'soft' },
    );
    if (unit !== undefined) sheet.text(-colW / 2 + 6, -42, unit, { size: 14, tone: 'soft', anchor: 'start' });
  });
  if (line) {
    const pts = list.map((b, i): At => [i * colW, y(b.value)]);
    const curve = through(pts);
    const height = (x: number) => {
      const j = curve.findIndex((p) => p[0] >= x);
      if (j <= 0) return curve[0][1];
      const [a, b] = [curve[j - 1], curve[j]];
      return a[1] + ((b[1] - a[1]) * (x - a[0])) / (b[0] - a[0] || 1);
    };
    sheet.part(() => {
      sheet.field(
        [0, 0, (list.length - 1) * colW, zero - 2],
        (x, py) => {
          const h = height(x);
          return py < h + 5 ? 0 : 0.6 * (1 - (py - h) / (zero - h + 8)) ** 1.2;
        },
        'sea',
      );
      sheet.row(curve, { size: 0.66, every: 7, tone: 'sea' });
    });
    list.forEach((b, i) =>
      sheet.part(() => {
        const [x, py] = pts[i];
        const say = i === best || i === 0 || i === list.length - 1;
        sheet.dot(x, py, say ? 1.6 : 1.1, 'ink');
        if (say) sheet.text(x, py - 22, number(b.value), { size: 17, weight: 650 });
        name(i);
      }),
    );
    return sheet;
  }
  list.forEach((b, i) =>
    sheet.part(() => {
      const x = i * colW;
      const [t, u] = b.value >= 0 ? [y(b.value), zero] : [zero + 10, y(b.value)];
      // The column stands on the grid, full at its end and lighter toward the line it grows from.
      const middle = Math.round(x / 8) * 8;
      sheet.field(
        [middle - half, t, middle + half, u],
        (_, py) => {
          const k = b.value >= 0 ? (py - t) / (u - t || 1) : (u - py) / (u - t || 1);
          return 0.98 - 0.62 * k;
        },
        i === best ? 'sea' : 'ink',
      );
      sheet.text(middle, b.value >= 0 ? t - 16 : u + 18, number(b.value), { size: 17, weight: 650 });
      if (b.value >= 0 || low === 0) name(i);
      else sheet.lines(x, zero - 16, wrap(b.name, colW - 8, 15, 2), { size: 15, tone: 'soft' });
    }),
  );
  return sheet;
}

/** What is left after each step: bands of dots that get narrower. */
export function funnel(steps: readonly { name: string; value: number }[]): Sheet {
  const sheet = new Sheet();
  const top = Math.max(...steps.map((s) => s.value)) || 1;
  const [W, H] = [470, Math.min(72, 420 / steps.length)];
  const half = (v: number) => Math.max(14, (v / top) * (W / 2));
  steps.forEach((s, i) =>
    sheet.part(() => {
      const [a, b] = [half(s.value), half(steps[i + 1]?.value ?? s.value * 0.86)];
      const y = i * (H + 8);
      const last = i === steps.length - 1;
      sheet.field(
        [-W / 2, y, W / 2, y + H - 4],
        (x, py) => {
          const edge = a + (b - a) * clamp((py - y) / H) ** 1.6;
          return Math.abs(x) > edge ? 0 : (0.4 + 0.52 * (i / Math.max(1, steps.length - 1))) * clamp((edge - Math.abs(x)) / 26 + 0.3);
        },
        last ? 'sea' : 'ink',
      );
      sheet.lines(-W / 2 - 24, y + H / 2 - 4, wrap(s.name, 200, 17, 2, 620), { weight: 620, anchor: 'end' });
      sheet.text(W / 2 + 24, y + H / 2 - (i > 0 ? 14 : 4), number(s.value), { size: 20, weight: 660, anchor: 'start' });
      if (i > 0)
        sheet.text(W / 2 + 24, y + H / 2 + 10, `${number(Math.round((s.value / top) * 1000) / 10)}% of the first`, {
          size: 13,
          tone: 'soft',
          anchor: 'start',
        });
    }),
  );
  return sheet;
}

/** So many out of so many, one mark for each. */
export function waffle({ value, of = 100, label }: { value: number; of?: number; label?: string }): Sheet {
  const sheet = new Sheet();
  const per = of <= 10 ? of : of <= 50 ? 10 : 20;
  const step = of <= 10 ? 74 : of <= 50 ? 52 : 32;
  const r = step * 0.36;
  const rows = Math.ceil(of / per);
  for (let row = 0; row < rows; row++)
    sheet.part(() => {
      for (let k = 0; k < per && row * per + k < of; k++) {
        const on = row * per + k < value;
        const [cx, cy] = [Math.round((k * step) / 8) * 8, Math.round((row * step) / 8) * 8];
        if (r < 14) sheet.dot(cx, cy, on ? 1.6 : 0.6, on ? 'sea' : 'soft');
        if (r < 14 && on)
          for (const [dx, dy] of [
            [8, 0],
            [-8, 0],
            [0, 8],
            [0, -8],
          ] as const)
            sheet.dot(cx + dx, cy + dy, 0.7, 'sea');
        if (r >= 14)
          sheet.field(
            [cx - r, cy - r, cx + r, cy + r],
            (x, y) => {
              const d = r - Math.hypot(x - cx, y - cy);
              return d < 0 ? 0 : on ? 0.98 * clamp(d / 5 + 0.55) : 0.24;
            },
            on ? 'sea' : 'ink',
          );
      }
    });
  sheet.part(() => {
    const mid = ((per - 1) * step) / 2;
    const y = rows * step + 34;
    sheet.text(mid, y, `${number(value)} in ${number(of)}`, { size: 40, weight: 700 });
    if (label !== undefined) sheet.lines(mid, y + 56, wrap(label, 420, 18, 2), { size: 18, tone: 'soft' });
  });
  return sheet;
}

/** How much where: every cell is a cluster of dots, the bigger the more. */
export function heatmap({ rows, columns, values, unit }: { rows: string[]; columns: string[]; values: number[][]; unit?: string }): Sheet {
  const sheet = new Sheet();
  const [cw, ch] = [columns.length > 8 ? 48 : 64, 48];
  const all = values.flat();
  const [low, top] = [Math.min(...all), Math.max(...all)];
  sheet.part(() => columns.forEach((c, i) => sheet.text(i * cw, -44, wrap(c, cw + 6, 14, 1)[0] ?? '', { size: 14, tone: 'soft' })));
  rows.forEach((name, j) =>
    sheet.part(() => {
      sheet.text(-cw / 2 - 18, j * ch, name, { size: 15, anchor: 'end' });
      columns.forEach((_, i) => {
        const v = values[j]?.[i] ?? low;
        const k = top === low ? 0.5 : (v - low) / (top - low);
        const [cx, cy] = [Math.round((i * cw) / 8) * 8, Math.round((j * ch) / 8) * 8];
        sheet.field([cx - 20, cy - 20, cx + 20, cy + 20], (x, y) => (0.1 + 0.95 * k) * clamp(1.32 - Math.hypot(x - cx, y - cy) / 21), 'sea');
      });
    }),
  );
  sheet.part(() => {
    const [y, x] = [rows.length * ch + 8, -8];
    sheet.text(x, y, `${number(low)}`, { size: 14, tone: 'soft', anchor: 'end' });
    for (let k = 0; k < 12; k++) sheet.dot(x + 14 + k * 9, y, 0.14 + (k / 11) * 0.9, 'sea');
    sheet.text(x + 130, y, `${number(top)}${unit === undefined ? '' : ` ${unit}`}`, { size: 14, tone: 'soft', anchor: 'start' });
  });
  return sheet;
}
