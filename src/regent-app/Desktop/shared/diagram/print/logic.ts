// Gates that work: the signals run through them, for every row of the truth
// table one after the other, and the lamp at the end goes on and off.
import { decide, depthOf, type Logic, namesIn, readLogic } from '../algorithms';
import type { MoreOf } from '../kinds';
import { bezier, width } from './lines';
import { type At, clamp, type Pen, Sheet } from './press';

/** The usual outline of a gate; the way out is at x = 30, or 38 behind a small ring. */
function outline(sheet: Sheet, gate: string, x: number, y: number): void {
  const put = (path: readonly At[]) => sheet.row(path.map(([a, b]): At => [x + a, y + b]), { size: 0.66, every: 6 });
  if (gate === 'NOT') put([[-22, -21], [22, 0], [-22, 21], [-22, -21]]);
  else if (gate.endsWith('AND')) put([[-26, -26], ...bezier([2, -26], [38, -26], [38, 26], [2, 26], 20), [-26, 26], [-26, -26]]);
  else {
    const back = (d: number) => bezier([-26 - d, 26], [-13 - d, 10], [-13 - d, -10], [-26 - d, -26], 14);
    put([...bezier([-26, -26], [6, -28], [20, -12], [30, 0], 16), ...bezier([30, 0], [20, 12], [6, 28], [-26, 26], 16), ...back(0)]);
    if (gate === 'XOR') put(back(10));
  }
  if (gate[0] === 'N') for (let k = 0; k < 6; k++) sheet.dot(x + (gate === 'NOT' ? 28 : 35) + 4.4 * Math.cos((k * Math.PI) / 3), y + 4.4 * Math.sin((k * Math.PI) / 3), 0.42);
}

export function logic(s: MoreOf<'logic'>): Sheet {
  const sheet = new Sheet();
  const root = readLogic(s.expression)!;
  const names = namesIn(root);
  const out = /^\s*(\w+)\s*=/.exec(s.expression)?.[1] ?? 'Out';
  const rows = Array.from({ length: 2 ** names.length }, (_, r) => names.map((_, i) => ((r >> (names.length - 1 - i)) & 1) === 1));
  const by = (row: readonly boolean[]) => (n: string) => row[names.indexOf(n)] ?? false;
  const fixed = names.some((n) => s.inputs[n] !== undefined) ? rows.findIndex((r) => r.every((v, i) => v === (s.inputs[names[i]] ?? false))) : -1;
  // It begins where the lamp is on, so a still picture shows something.
  const first = Math.max(0, rows.findIndex((r) => decide(root, by(r))));
  const now = (t: number) => (fixed >= 0 ? fixed : (first + Math.floor(t / 1.9)) % rows.length);

  const [colW, rowH, deep] = [134, 58, depthOf(root)];
  const spot = new Map<Logic, At>();
  let leaves = 0;
  const lay = (l: Logic): number => {
    const y = 'name' in l ? leaves++ * rowH : l.of.map(lay).reduce((a, v, _, all) => a + v / all.length, 0);
    spot.set(l, [depthOf(l) * colW, y]);
    return y;
  };
  lay(root);
  /** A wire whose dots are large and teal while it carries a one. */
  const wire = (path: readonly At[], l: Logic) => {
    const dots: At[] = [];
    let rest = 0;
    path.slice(1).forEach((b, i) => { const a = path[i]; const long = Math.hypot(b[0] - a[0], b[1] - a[1]); for (let d = rest; d < long; d += 8) dots.push([a[0] + ((b[0] - a[0]) * d) / long, a[1] + ((b[1] - a[1]) * d) / long]); rest = long === 0 ? rest : (8 - ((long - rest) % 8)) % 8; });
    const xs = path.map((p) => p[0]);
    const ys = path.map((p) => p[1]);
    sheet.live([Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)], (t, pen: Pen) => {
      const on = decide(l, by(rows[now(t)]));
      dots.forEach(([x, y], k) => pen(x, y, on ? 0.52 + 0.4 * Math.max(0, Math.sin(k * 0.55 - t * 7)) : 0.26, on ? 'sea' : 'soft'));
    });
  };
  const draw = (l: Logic): void => {
    const [x, y] = spot.get(l)!;
    if ('name' in l) return void sheet.part(() => sheet.text(-14, y, l.name, { size: 19, weight: 660, anchor: 'end' }));
    l.of.forEach(draw);
    sheet.part(() => {
      outline(sheet, l.gate, x, y);
      sheet.text(x, y - 42, l.gate, { size: 13, weight: 620, tone: 'soft' });
      l.of.forEach((k, i) => {
        const [kx, ky] = spot.get(k)!;
        const from = 'name' in k ? 0 : kx + (k.gate[0] === 'N' ? 42 : 34);
        const into = y + (i - (l.of.length - 1) / 2) * (l.of.length > 2 ? 15 : 24);
        const bend = x - 62 - (Math.abs(ky - y) < 1 ? 0 : 8);
        wire([[from, ky], [bend, ky], [bend, into], [x - (l.gate === 'NOT' ? 26 : l.gate === 'XOR' ? 38 : 24), into]], k);
      });
    });
  };
  draw(root);
  const [ex, ey] = spot.get(root)!;
  sheet.part(() => {
    wire([[ex + 42, ey], [ex + 78, ey]], root);
    sheet.live([ex + 78, ey - 26, ex + 130, ey + 26], (t, pen) => {
      const on = decide(root, by(rows[now(t)]));
      for (let a = -14; a <= 14; a += 7) for (let b = -14; b <= 14; b += 7) if (a * a + b * b < 220) pen(ex + 102 + a, ey + b, on ? 0.95 : 0.3, on ? 'sea' : 'soft');
      if (on) for (let k = 0; k < 12; k++) pen(ex + 102 + 24 * Math.cos((k * Math.PI) / 6), ey + 24 * Math.sin((k * Math.PI) / 6), 0.4 + 0.12 * Math.sin(t * 5), 'sea');
    });
    sheet.text(ex + 102, ey + 40, out, { size: 16, weight: 650 });
  });

  // The truth table, with a mark at the row that is running.
  const cols = [...names, out];
  const wide = cols.map((n) => Math.max(38, width(n, 16, 650) + 18));
  const left = ex + 190;
  const at = (i: number) => left + wide.slice(0, i).reduce((a, b) => a + b, 0) + wide[i] / 2;
  const top = ((leaves - 1) * rowH) / 2 - ((rows.length + 0.6) * 25) / 2;
  sheet.part(() => {
    cols.forEach((n, i) => sheet.text(at(i), top, n, { size: 16, weight: 650 }));
    sheet.row([[left, top + 17], [left + wide.reduce((a, b) => a + b, 0), top + 17]], { size: 0.4, tone: 'soft' });
  });
  rows.forEach((r, k) => sheet.part(() => {
    const y = top + 36 + k * 25;
    [...r, decide(root, by(r))].forEach((v, i) => sheet.text(at(i), y, v ? '1' : '0', { size: 15, weight: v ? 680 : 480, tone: i === names.length && v ? 'sea' : v ? 'ink' : 'soft' }));
    sheet.live([left - 22, y - 6, left - 8, y + 6], (t, pen) => { if (now(t) === k) for (const [a, b] of [[0, 0], [-6, -5], [-6, 5], [-6, 0]]) pen(left - 10 + a, y + b, 0.8 * clamp((fixed >= 0 ? 1 : t % 1.9) * 6, 0.3, 1), 'sea'); });
  }));
  return sheet;
}
