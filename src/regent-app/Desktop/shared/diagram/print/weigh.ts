// Two sides on a pair of scales, and what flows from where to where.
import { bezier, number, wrap } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

/** What speaks for it and against it, weighed: the heavier side goes down. */
export function balance({
  left,
  right,
}: {
  left: { name: string; items: string[]; weight?: number };
  right: { name: string; items: string[]; weight?: number };
}): Sheet {
  const sheet = new Sheet();
  const [a, b] = [left.weight ?? left.items.length, right.weight ?? right.items.length];
  const tilt = clamp((b - a) / Math.max(1, a + b), -1, 1) * 0.42;
  const arm = 226;
  const end = (d: number): At => [d * arm * Math.cos(tilt), d * arm * Math.sin(tilt)];
  sheet.part(() => {
    sheet.row([end(-1), [0, 0], end(1)], { size: 0.92, every: 7 });
    for (let y = 14; y < 236; y += 8) for (const x of [-4, 4]) sheet.dot(x, y, 0.5 + 0.3 * (y / 236));
    sheet.field([-74, 236, 74, 262], (x, y) => (Math.abs(x) < 30 + (y - 236) * 1.7 ? 0.9 : 0));
    sheet.chip(0, 0, 20, 20, { fill: 'sea', r: 10, reach: 22, strong: 0.7 });
  });
  (
    [
      [left, -1, a > b],
      [right, 1, b >= a && a !== b],
    ] as const
  ).forEach(([side, d, heavy]) =>
    sheet.part(() => {
      const [x, y] = end(d);
      const tone: Tone = heavy ? 'sea' : 'ink';
      const dish = y + 96;
      sheet.row(
        [
          [x, y + 10],
          [x - 78, dish - 8],
        ],
        { size: 0.24, tone: 'soft' },
      );
      sheet.row(
        [
          [x, y + 10],
          [x + 78, dish - 8],
        ],
        { size: 0.24, tone: 'soft' },
      );
      sheet.field(
        [x - 92, dish, x + 92, dish + 34],
        (px, py) => {
          const k = 1 - ((px - x) / 92) ** 2;
          return py - dish <= 32 * k ? 0.9 - 0.4 * ((py - dish) / 34) : 0;
        },
        tone,
      );
      // A weight on the dish for each point.
      side.items.slice(0, 6).forEach((_, i, all) => {
        const cx = x + (i - (all.length - 1) / 2) * 27;
        for (let k = 0; k < 7; k++)
          sheet.dot(
            cx + (k === 0 ? 0 : 7.6 * Math.cos((k * Math.PI) / 3)),
            dish - 16 + (k === 0 ? 0 : 7.6 * Math.sin((k * Math.PI) / 3)),
            0.86,
            tone,
          );
      });
      const lines = side.items.slice(0, 6).map((t) => wrap(t, 230, 15, 2));
      let ty = dish + 66;
      wrap(side.name, 230, 20, 2, 660).forEach((l) => {
        sheet.text(x, ty, l, { size: 20, weight: 660 });
        ty += 26;
      });
      for (const l of lines)
        for (const t of l) {
          sheet.text(x, ty, t, { size: 15, tone: 'soft' });
          ty += 20;
        }
    }),
  );
  return sheet;
}

/** Where it comes from and where it goes: streams as wide as what flows in them. */
export function streams(flows: readonly { from: string; to: string; value: number }[], unit?: string): Sheet {
  const sheet = new Sheet();
  const names = [...new Set(flows.flatMap((f) => [f.from, f.to]))];
  const col = new Map(names.map((n) => [n, 0]));
  for (let k = 0; k < names.length; k++)
    for (const f of flows) if (f.from !== f.to && col.get(f.from)! + 1 > col.get(f.to)! && col.get(f.from)! < 4) col.set(f.to, col.get(f.from)! + 1);
  const total = (n: string) =>
    Math.max(
      flows.filter((f) => f.from === n).reduce((a, f) => a + f.value, 0),
      flows.filter((f) => f.to === n).reduce((a, f) => a + f.value, 0),
    );
  const last = Math.max(...col.values());
  const cols = Array.from({ length: last + 1 }, (_, c) => names.filter((n) => col.get(n) === c));
  const most = Math.max(...cols.map((c) => c.reduce((a, n) => a + total(n), 0))) || 1;
  const gap = 44;
  const H = 330;
  const scale = (H - gap * (Math.max(...cols.map((c) => c.length)) - 1)) / most;
  const colW = last > 1 ? 300 : 460;
  const top = new Map<string, number>();
  for (const c of cols) {
    let y = (H - c.reduce((a, n) => a + total(n) * scale, 0) - gap * (c.length - 1)) / 2;
    for (const n of c) {
      top.set(n, y);
      y += total(n) * scale + gap;
    }
  }
  const [out, into] = [new Map(top), new Map(top)];
  const biggest = flows.reduce((a, f) => (f.value > a.value ? f : a));
  names.forEach((n) =>
    sheet.part(() => {
      const [x, y, h] = [col.get(n)! * colW, top.get(n)!, Math.max(8, total(n) * scale)];
      sheet.field([x - 8, y, x + 8, y + h], () => 1, 'ink');
      const c = col.get(n)!;
      const [tx, anchor] = c === 0 ? [x - 22, 'end' as const] : c === last ? [x + 22, 'start' as const] : [x, 'middle' as const];
      const lines = wrap(n, 170, 17, 2, 620);
      const ty = c === 0 || c === last ? y + h / 2 - 8 : y - 26 - (lines.length - 1) * 10;
      lines.forEach((l, i) => sheet.text(tx, ty + (i - (lines.length - 1) / 2) * 20, l, { weight: 620, anchor }));
      if (c === 0 || c === last)
        sheet.text(tx, ty + lines.length * 11 + 10, `${number(total(n))}${unit === undefined ? '' : ` ${unit}`}`, { size: 14, tone: 'soft', anchor });
      for (const f of flows.filter((o) => o.from === n)) {
        const t = f.value * scale;
        const [ya, yb] = [out.get(n)!, into.get(f.to)!];
        out.set(n, ya + t);
        into.set(f.to, yb + t);
        const [xa, xb] = [x + 16, col.get(f.to)! * colW - 16];
        const lanes = Math.max(1, Math.round(t / 8));
        for (let k = 0; k < lanes; k++) {
          const o = lanes === 1 ? t / 2 : ((k + 0.5) / lanes) * t;
          const mid = (xa + xb) / 2;
          const side = lanes === 1 ? 1 : 1 - Math.abs((k + 0.5) / lanes - 0.5) * 0.9;
          sheet.row(bezier([xa, ya + o], [mid, ya + o], [mid, yb + o], [xb, yb + o]), { size: 0.62 * side, tone: f === biggest ? 'sea' : 'soft' });
        }
      }
    }),
  );
  return sheet;
}
