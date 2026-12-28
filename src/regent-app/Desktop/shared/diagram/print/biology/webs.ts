// Who lives on whom: a food web that sorts itself into levels, and the little
// that is left of the energy at each step.
import type { MoreOf } from '../../kinds';
import { foodLevels } from '../../living';
import { bezier, number, plate, width, wrap } from '../lines';
import { type At, Sheet, type Tone } from '../press';
import { during, noise } from './shapes';
import { note } from './tags';

const RUNGS = ['Make their own food', 'Eat plants', 'Hunters', 'Hunters of hunters', 'At the very top'];
export function foodweb(s: MoreOf<'foodweb'>): Sheet {
  const sheet = new Sheet();
  const ties = s.eats.filter((e) => e.eater !== e.food);
  const names = [...new Set(ties.flatMap((e) => [e.food, e.eater]))].slice(0, 14);
  const level = foodLevels(names, ties);
  const row = (n: string) => Math.min(5, Math.round(level.get(n) ?? 1)) - 1;
  // Without one of them, who has nothing left to eat?
  const gone = new Set(names.filter((n) => s.without !== '' && n.toLowerCase() === s.without.toLowerCase()));
  for (let before = -1; gone.size > 0 && before !== gone.size;) { before = gone.size; for (const n of names) { const foods = ties.filter((e) => e.eater === n); if (foods.length > 0 && foods.every((e) => gone.has(e.food))) gone.add(n); } }
  const lines = new Map(names.map((n) => [n, wrap(n, 112, 16, 2, 640)]));
  const wide = (n: string) => Math.max(64, ...lines.get(n)!.map((l) => width(l, 16, 640) + 30));
  const at = new Map<string, At>();
  const H = 118;
  // One row for each level; too many of one level stand in two.
  const rows: string[][] = [];
  for (let l = 0; l < 5; l++) {
    let own: string[] = [];
    for (const n of names.filter((m) => row(m) === l)) { if (own.reduce((a, m) => a + wide(m) + 56, wide(n)) > 640) { rows.push(own); own = []; } own.push(n); }
    if (own.length > 0) rows.push(own);
  }
  rows.forEach((all, i) => {
    // Each stands over the middle of what it eats, then they make room for each other.
    const want = new Map(all.map((n, k) => { const foods = ties.filter((e) => e.eater === n && at.has(e.food)).map((e) => at.get(e.food)![0]); return [n, foods.length === 0 ? (k - (all.length - 1) / 2) * 150 : foods.reduce((a, b) => a + b, 0) / foods.length + k * 0.01] as const; }));
    const order = [...all].sort((a, b) => want.get(a)! - want.get(b)!);
    const x = order.map((n) => want.get(n)!);
    for (let round = 0; round < 90; round++) for (let k = 1; k < order.length; k++) { const miss = (wide(order[k]) + wide(order[k - 1])) / 2 + 56 - (x[k] - x[k - 1]); if (miss > 0) { x[k] += miss / 2; x[k - 1] -= miss / 2; } }
    order.forEach((n, k) => at.set(n, [x[k], -i * H]));
  });
  const left = Math.min(...names.map((n) => at.get(n)![0] - wide(n) / 2)) - 40;
  /** Arrows that end at the same place stand beside each other, in the order they come from. */
  const spread = (n: string, other: string, all: readonly string[]) => { const order = [...all].sort((a, b) => at.get(a)![0] - at.get(b)![0]); return (order.indexOf(other) - (order.length - 1) / 2) * Math.min(30, (wide(n) - 24) / Math.max(1, order.length - 1)); };
  ties.forEach(({ eater, food }) => {
    const [a, b] = [at.get(food), at.get(eater)];
    if (a === undefined || b === undefined) return;
    const dead = gone.has(food) || gone.has(eater);
    const same = (k: 'eater' | 'food', n: string) => ties.filter((e) => e[k] === n && at.has(e.food) && at.has(e.eater) && at.get(e.food)![1] !== at.get(e.eater)![1]);
    const side = Math.sign(b[0] - a[0]) || 1;
    // Side by side it goes straight over, else up (or down) in a soft bend.
    const up = Math.sign(a[1] - b[1]);
    const from: At = up === 0 ? [a[0] + side * (wide(food) / 2 + 14), a[1]] : [a[0] + spread(food, eater, same('food', food).map((e) => e.eater)) * 0.7, a[1] - up * 26];
    const to: At = up === 0 ? [b[0] - side * (wide(eater) / 2 + 14), b[1]] : [b[0] + spread(eater, food, same('eater', eater).map((e) => e.food)), b[1] + up * 30];
    sheet.part(() => sheet.row(up === 0 ? [from, to] : bezier(from, [from[0], from[1] - up * 40], [to[0], to[1] + up * 44], to), { size: dead ? 0.22 : 0.44, tone: dead ? 'soft' : 'sea', arrow: !dead }));
  });
  names.forEach((n) => sheet.part(() => {
    const [x, y] = at.get(n)!;
    const [w, h, dead] = [wide(n), lines.get(n)!.length * 19 + 16, gone.has(n)];
    sheet.cover(plate(x - w / 2 - 6, y - h / 2 - 6, w + 12, h + 12, 16));
    sheet.chip(x, y, w, h, { r: 16, reach: 13, strong: dead ? 0.2 : 0.62, tone: dead ? 'soft' : 'ink' });
    sheet.lines(x, y, lines.get(n)!, { size: 16, weight: 640, clear: false, tone: dead ? 'soft' : 'ink' }, 1.2);
  }));
  rows.forEach((all, i) => { if (i > 0 && row(rows[i - 1][0]) === row(all[0])) return; sheet.part(() => { sheet.text(left, -i * H - 8, `Level ${row(all[0]) + 1}`, { size: 14, weight: 640, anchor: 'end' }); note(sheet, left, -i * H + 12, RUNGS[row(all[0])], 116, { anchor: 'end' }); }); });
  if (gone.size > 0) sheet.part(() => { const rest = [...gone].slice(1).map((n) => n.toLowerCase()); const mid = [...at.values()].reduce((a, p) => a + p[0], 0) / names.length; wrap(rest.length === 0 ? `Without ${s.without.toLowerCase()}, all others still find food` : `Without ${s.without.toLowerCase()}, there is no food left for: ${rest.join(', ')}`, 560, 17, 3, 640).forEach((l, i) => sheet.text(mid, 62 + i * 22, l, { size: 17, weight: 640 })); });
  return sheet;
}

/** Every dot is the same amount of energy, so nine of ten really go missing. */
export function trophic(s: MoreOf<'trophic'>): Sheet {
  const sheet = new Sheet();
  const part = s.percent / 100;
  const full = 1000;
  const many = s.levels.map((_, i) => full * part ** i);
  const [P, gap] = [8, 58];
  let y = 0;
  const tops: number[] = [];
  s.levels.forEach((name, i) => sheet.part(() => {
    const k = Math.max(1, Math.round(many[i]));
    const tone: Tone = i === 0 ? 'ink' : 'sea';
    // Rows that get wider downward, and exactly as many dots as there is energy.
    const high = Math.max(1, Math.round(Math.sqrt(k / 2.3)));
    const rows = Array.from({ length: high }, (_, r) => Math.floor((k / high) * (high === 1 ? 1 : 0.62 + (0.76 * r) / (high - 1))));
    for (let left = k - rows.reduce((a, b) => a + b, 0), r = high - 1; left > 0; left--, r = r === 0 ? high - 1 : r - 1) rows[r]++;
    const c = rows[high - 1];
    rows.forEach((own, r) => { for (let j = 0; j < own; j++) sheet.dot((j - (own - 1) / 2) * P, y - (high - 1 - r) * P, many[i] < 1 ? Math.max(0.3, Math.sqrt(many[i])) * 1.3 : 0.95, tone); });
    const mid = y - ((high - 1) * P) / 2;
    sheet.row([[(c * P) / 2 + 12, mid], [282, mid]], { size: 0.3, tone: 'soft', every: 7 });
    const lines = wrap(name, 170, 17, 2, 660);
    sheet.lines(292, mid - 9, lines, { size: 17, weight: 660, anchor: 'start' }, 1.15);
    const v = s.energy * part ** i;
    sheet.text(292, mid + 4 + lines.length * 9, `${number(v >= 10 ? Math.round(v) : Number(v.toPrecision(2)))} ${s.unit}`, { size: 14, tone: 'soft', anchor: 'start' });
    y -= (high - 1) * P + gap;
    tops.push(y + gap);
  }));
  // One of ten goes on up, the others leave as heat.
  sheet.part(() => {
    sheet.live([-264, y, 264, 0], (t, put) => tops.slice(0, -1).forEach((top, i) => { for (let j = 0; j < 20; j++) {
      const k = (t * 0.16 + noise(j, i)) % 1;
      const on = j / 20 < part;
      const x0 = (noise(j, i + 5) - 0.5) * Math.min(150, Math.sqrt(many[i] * 3) * P);
      const size = 1.25 * during(k, 0, 0.12) * (1 - during(k, 0.8, 1));
      if (on) put(x0 * (1 - k), top - 8 - (gap - 18) * k, size, 'sea');
      else put(x0 + Math.sign(x0 || 1) * 110 * k ** 1.3, top - 8 - (gap - 22) * k + 5 * Math.sin(k * 9 + j), size * 0.7, 'soft');
    } }));
    sheet.text(-250, y + gap / 2 + (tops[0] - y) * 0.34, 'Heat', { size: 15, tone: 'soft', anchor: 'start' });
  });
  sheet.part(() => { sheet.text(0, 42, `Only ${number(s.percent)}% goes on to the next level`, { size: 18, weight: 650 }); sheet.text(0, 66, 'the rest is used to live and leaves as heat', { size: 14, tone: 'soft' }); });
  return sheet;
}
