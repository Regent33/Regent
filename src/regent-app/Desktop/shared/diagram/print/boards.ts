// Side by side: a comparison, a mind map, four fields and a table.
import { bezier, circle, outside, plate, width, wrap } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

/** Two to four things and what speaks for each. */
export function compare(items: readonly { name: string; points: string[] }[]): Sheet {
  const sheet = new Sheet();
  const colW = items.length > 3 ? 216 : 262;
  const gap = 46;
  const rows = items.map((it) => it.points.map((p) => wrap(p, colW - 34, 16, 4)));
  items.forEach((it, i) =>
    sheet.part(() => {
      const x = i * (colW + gap);
      const tone: Tone = i === 0 ? 'ink' : i === 1 ? 'sea' : 'soft';
      const name = wrap(it.name, colW - 48, 20, 2, 660);
      const [w, h] = [Math.max(...name.map((l) => width(l, 20, 660))) + 44, name.length * 25 + 20];
      sheet.chip(x + w / 2, h / 2 - 66, w, h, { fill: tone === 'soft' ? undefined : tone });
      sheet.lines(x + w / 2, h / 2 - 66, name, { size: 20, weight: 660, tone: tone === 'soft' ? 'ink' : 'paper', clear: false });
      let y = h - 10;
      for (const lines of rows[i]) {
        sheet.dot(x + 6, y, 1.15, tone === 'soft' ? 'ink' : tone);
        lines.forEach((l, k) => sheet.text(x + 24, y + k * 20, l, { size: 16, anchor: 'start' }));
        y += lines.length * 20 + 16;
      }
    }),
  );
  return sheet;
}

/** A thought and what grows out of it, to both sides. */
export function mindmap(title: string, branches: readonly { label: string; children: string[] }[]): Sheet {
  const sheet = new Sheet();
  const core = wrap(title, 150, 19, 4, 660);
  const R = Math.max(62, Math.max(...core.map((l) => width(l, 19, 660))) / 2 + 24, core.length * 13 + 26);
  const sides = [branches.filter((_, i) => i % 2 === 0), branches.filter((_, i) => i % 2 === 1)];
  const rows = (b: { children: string[] }) => b.children.flatMap((c) => [wrap(c, 190, 15, 2)]);
  const tall = (b: { label: string; children: string[] }) =>
    Math.max(
      wrap(b.label, 150, 17, 2, 620).length * 21 + 26,
      rows(b).reduce((a, l) => a + l.length * 19 + 7, 0),
    ) + 26;
  sheet.part(() => {
    sheet.disc(0, 0, R + 44, { soft: 62, strong: 0.95 });
    sheet.mark(circle(0, 0, R), 'ink', [-R, -R, R, R]);
    sheet.lines(0, 0, core, { size: 19, weight: 660, tone: 'paper', clear: false });
  });
  const order = branches.map((b) => b);
  const placed = new Map<(typeof branches)[number], { x: number; y: number; right: boolean }>();
  sides.forEach((list, s) => {
    const all = list.reduce((a, b) => a + tall(b), 0);
    let y = -all / 2;
    for (const b of list) {
      placed.set(b, { x: (s === 0 ? 1 : -1) * (R + 160), y: y + tall(b) / 2, right: s === 0 });
      y += tall(b);
    }
  });
  order.forEach((b) =>
    sheet.part(() => {
      const { x, y, right } = placed.get(b)!;
      const d = right ? 1 : -1;
      const lines = wrap(b.label, 150, 17, 2, 620);
      const [w, h] = [Math.max(...lines.map((l) => width(l, 17, 620))) + 38, lines.length * 21 + 20];
      const from = Math.atan2(y * 0.7, x);
      const start: At = [Math.cos(from) * (R + 24), Math.sin(from) * (R + 24)];
      const edge = x - (d * w) / 2;
      sheet.row(bezier(start, [start[0] + d * 50, start[1]], [edge - d * 70, y], [edge - d * 12, y]), { tone: 'sea', size: 0.7, grow: -0.3 });
      sheet.chip(x, y, w, h, { strong: 0.66 });
      sheet.lines(x, y, lines, { weight: 620, clear: false });
      const kids = rows(b);
      const high = kids.reduce((a, l) => a + l.length * 19 + 7, 0) - 7;
      let ky = y - high / 2 + 9;
      const kx = x + d * (w / 2 + 64);
      for (const l of kids) {
        const mid = ky + ((l.length - 1) * 19) / 2;
        sheet.row(bezier([x + d * (w / 2 + 14), y], [x + d * (w / 2 + 36), y], [kx - d * 34, mid], [kx - d * 12, mid]), { size: 0.24, tone: 'soft' });
        l.forEach((t, k) => sheet.text(kx, ky + k * 19, t, { size: 15, anchor: right ? 'start' : 'end' }));
        ky += l.length * 19 + 7;
      }
    }),
  );
  return sheet;
}

/** Four fields; the paper gets denser toward "a lot of both". */
export function quadrant({
  xAxis,
  yAxis,
  points,
}: {
  xAxis: readonly [string, string];
  yAxis: readonly [string, string];
  points: readonly { label: string; x: number; y: number }[];
}): Sheet {
  const sheet = new Sheet();
  const [W, H] = [640, 392];
  sheet.part(() => {
    sheet.field([0, 0, W, H], (x, y) => {
      if (Math.abs(x - W / 2) < 7 || Math.abs(y - H / 2) < 7) return 0;
      const edge = clamp(Math.min(x, W - x, y, H - y) / 56 + 0.1);
      return (0.1 + 0.34 * ((x / W) * (1 - y / H)) ** 1.2) * edge;
    });
    sheet.text(0, H + 26, xAxis[0], { size: 15, tone: 'soft', anchor: 'start' });
    sheet.text(W, H + 26, xAxis[1], { size: 15, tone: 'soft', anchor: 'end' });
    sheet.row(
      [
        [width(xAxis[0], 15) + 18, H + 26],
        [W - width(xAxis[1], 15) - 18, H + 26],
      ],
      { size: 0.24, tone: 'soft', arrow: true },
    );
    sheet.lines(-18, 12, wrap(yAxis[1], 120, 15, 2), { size: 15, tone: 'soft', anchor: 'end' });
    sheet.lines(-18, H - 12, wrap(yAxis[0], 120, 15, 2), { size: 15, tone: 'soft', anchor: 'end' });
    sheet.row(
      [
        [-22, H - 44],
        [-22, 44],
      ],
      { size: 0.24, tone: 'soft', arrow: true },
    );
  });
  const taken: (readonly [number, number, number, number])[] = points.map((p) => [
    p.x * W - 12,
    (1 - p.y) * H - 12,
    p.x * W + 12,
    (1 - p.y) * H + 12,
  ]);
  points.forEach((p) =>
    sheet.part(() => {
      const [x, y] = [p.x * W, (1 - p.y) * H];
      const lines = wrap(p.label, 150, 15, 2, 620);
      const [w, h] = [Math.max(...lines.map((l) => width(l, 15, 620))), lines.length * 18];
      // Beside, under or over its point: wherever nothing stands yet.
      const spots = [
        [x + 18, y, 'start'],
        [x - 18, y, 'end'],
        [x, y + 16 + h / 2, 'middle'],
        [x, y - 16 - h / 2, 'middle'],
      ] as const;
      const box = ([bx, by, a]: (typeof spots)[number]) => {
        const l = a === 'start' ? bx : a === 'end' ? bx - w : bx - w / 2;
        return [l - 3, by - h / 2 - 2, l + w + 3, by + h / 2 + 2] as const;
      };
      const free = (b: readonly [number, number, number, number]) =>
        taken.reduce(
          (a, t) => a + Math.max(0, Math.min(b[2], t[2]) - Math.max(b[0], t[0])) * Math.max(0, Math.min(b[3], t[3]) - Math.max(b[1], t[1])),
          0,
        ) + (b[0] < 0 || b[2] > W ? 900 : 0);
      const best = [...spots].sort((a, b) => free(box(a)) - free(box(b)))[0];
      taken.push(box(best));
      sheet.chip(x, y, 14, 14, { fill: 'sea', r: 7, reach: 20, strong: 0.6 });
      sheet.lines(best[0], best[1], lines, { size: 15, weight: 620, anchor: best[2] }, 1.2);
    }),
  );
  return sheet;
}

/** Cells with a head: a Punnett square, a truth table, a timetable. */
export function grid({ columns, rows }: { columns: string[]; rows: { label: string; cells: string[] }[] }): Sheet {
  const sheet = new Sheet();
  const named = rows.some((r) => r.label !== '');
  const colW = Math.max(96, ...columns.map((c) => width(c, 18, 650) + 44), ...rows.flatMap((r) => r.cells.map((c) => width(c, 18) + 44)));
  const left = named ? Math.max(70, ...rows.map((r) => width(r.label, 18, 650) + 36)) : 0;
  const [W, rowH] = [left + columns.length * colW, 56];
  sheet.part(() => {
    sheet.field([-4, -30, W + 4, 30], (x, y) => {
      const d = outside(x, y, left + (W - left) / 2, 0, W - left, 48, 20);
      return d < 0 ? 0 : 0.78 * clamp(1 - d / 26) ** 1.4;
    });
    sheet.mark(plate(left, -24, W - left, 48, 20), 'ink');
    columns.forEach((c, i) => sheet.text(left + (i + 0.5) * colW, 0, c, { size: 18, weight: 650, tone: 'paper', clear: false }));
  });
  rows.forEach((r, j) =>
    sheet.part(() => {
      const y = (j + 1) * rowH + 6;
      if (named) sheet.text(left - 22, y, r.label, { size: 18, weight: 650, anchor: 'end' });
      r.cells.forEach((c, i) => sheet.text(left + (i + 0.5) * colW, y, c, { size: 18 }));
      if (j < rows.length - 1)
        sheet.row(
          [
            [left + 14, y + rowH / 2],
            [W - 14, y + rowH / 2],
          ],
          { size: 0.2, tone: 'soft' },
        );
    }),
  );
  for (let i = 1; i < columns.length; i++)
    sheet.part(() => {
      for (let y = 40; y < rows.length * rowH + 24; y += 8) sheet.dot(left + i * colW, y, 0.16, 'soft');
    });
  return sheet;
}
