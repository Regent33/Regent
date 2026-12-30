// Algorithms at work: a search tree, a list that is halved, the cheapest way
// through a net, how work grows, and a function that calls itself.
import { type Call, calls, cheapest, halving, type Leaf, lookFor, searchTree } from '../algorithms';
import type { MoreOf } from '../kinds';
import { frame } from './axes';
import { bezier, number, plate, width } from './lines';
import { type At, clamp, Sheet, type Tone } from './press';

const ONES = ['One look', 'Two looks', 'Three looks', 'Four looks', 'Five looks'];
const looks = (n: number) => ONES[n - 1] ?? `${n} looks`;
/** A signal that runs through points, waits, and begins again. */
export function runner(sheet: Sheet, path: readonly At[], speed = 0.55): void {
  if (path.length < 2) return;
  const [xs, ys] = [path.map((p) => p[0]), path.map((p) => p[1])];
  sheet.live([Math.min(...xs) - 6, Math.min(...ys) - 6, Math.max(...xs) + 6, Math.max(...ys) + 6], (t, pen) => {
    const k = (t % ((path.length - 1) * speed + 1.1)) / speed;
    for (const [lag, size] of [[0, 1.5], [0.12, 1.05], [0.24, 0.7]]) {
      const q = clamp(k - lag, 0, path.length - 1);
      const i = Math.min(path.length - 2, Math.floor(q));
      pen(path[i][0] + (path[i + 1][0] - path[i][0]) * (q - i), path[i][1] + (path[i + 1][1] - path[i][1]) * (q - i), size, 'sea');
    }
  });
}

export function searchtree(s: MoreOf<'searchtree'>): Sheet {
  const sheet = new Sheet();
  const root = searchTree(s.values)!;
  const way = s.find === undefined ? [] : lookFor(root, s.find);
  const step = Math.max(46, Math.max(...s.values.map((v) => width(number(v), 17, 640))) + 26);
  const at = new Map<number, At>();
  let next = 0;
  const lay = (l: Leaf | undefined, deep: number): void => { if (l === undefined) return; lay(l.left, deep + 1); at.set(l.value, [next++ * step, deep * 76]); lay(l.right, deep + 1); };
  lay(root, 0);
  const draw = (l: Leaf, up?: number): void => {
    const [x, y] = at.get(l.value)!;
    const on = way.includes(l.value);
    sheet.part(() => {
      if (up !== undefined) { const [ux, uy] = at.get(up)!; const long = Math.hypot(x - ux, y - uy); sheet.row([[ux + ((x - ux) * 26) / long, uy + ((y - uy) * 26) / long], [x - ((x - ux) * 26) / long, y - ((y - uy) * 26) / long]], { size: on ? 0.72 : 0.36, tone: on ? 'sea' : 'ink' }); }
      const found = on && l.value === s.find;
      sheet.chip(x, y, 40, 40, { r: 20, reach: 15, strong: 0.6, tone: on ? 'sea' : 'ink', ...(found ? { fill: 'sea' as Tone } : {}) });
      sheet.text(x, y, number(l.value), { size: 17, weight: 640, tone: found ? 'paper' : 'ink', clear: false });
    });
    if (l.left) draw(l.left, l.value);
    if (l.right) draw(l.right, l.value);
  };
  draw(root);
  if (s.find === undefined) return sheet;
  sheet.part(() => runner(sheet, way.map((v): At => { const [x, y] = at.get(v)!; return [x, y - 27]; })));
  const low = Math.max(...[...at.values()].map((p) => p[1]));
  const there = way[way.length - 1] === s.find;
  sheet.part(() => sheet.text(((next - 1) * step) / 2, low + 62, there ? `${looks(way.length)} to find ${number(s.find!)} among ${next}` : `${number(s.find!)} is not there: ${looks(way.length).toLowerCase()} are enough to know`, { size: 17, weight: 620 }));
  return sheet;
}

export function halvingSheet(s: MoreOf<'halving'>): Sheet {
  const sheet = new Sheet();
  const list = [...s.values].sort((a, b) => a - b);
  const steps = halving(list, s.find);
  const w = Math.max(42, Math.max(...list.map((v) => width(number(v), 17, 640))) + 18);
  steps.forEach((st, k) => sheet.part(() => {
    const y = k * 74;
    if (k > 0) sheet.row([[(st.mid) * w, y - 48], [st.mid * w, y - 28]], { size: 0.5, tone: 'sea', arrow: true });
    list.forEach((v, i) => {
      const [inside, on] = [i >= st.from && i <= st.to, i === st.mid];
      if (on) sheet.mark(plate(i * w - w / 2 + 3, y - 19, w - 6, 38, 10), 'sea');
      sheet.text(i * w, y, number(v), { size: inside ? 17 : 14, weight: inside ? 640 : 460, tone: on ? 'paper' : inside ? 'ink' : 'soft', clear: !on });
    });
    const [l, r] = [st.from * w - w / 2, st.to * w + w / 2];
    for (const e of [-24, 24]) sheet.row([[l, y + e], [r, y + e]], { size: 0.46, every: 7 });
  }));
  const last = steps[steps.length - 1];
  const there = list[last.mid] === s.find;
  sheet.part(() => sheet.text(((list.length - 1) * w) / 2, steps.length * 74 - 14, `${looks(steps.length)} ${there ? `to find ${number(s.find)}` : `to know ${number(s.find)} is not there`}, one by one it takes ${there ? last.mid + 1 : list.length}`, { size: 17, weight: 620 }));
  return sheet;
}

export const nameWidth = (n: string) => Math.max(46, width(n, 16, 630) + 28);
/** Where the places of a net stand: as many columns from the start as steps, the goal last. */
export function standing(names: readonly string[], ways: readonly { from: string; to: string }[], start: string, goal = ''): Map<string, At> {
  const hops = new Map([[start, 0]]);
  for (let k = 0; k < names.length; k++) for (const w of ways) for (const [a, b] of [[w.from, w.to], [w.to, w.from]]) if (hops.get(a) === k && !hops.has(b)) hops.set(b, k + 1);
  const far = Math.max(0, ...names.filter((n) => n !== goal).map((n) => hops.get(n) ?? 1));
  const columns = Array.from({ length: far + 2 }, (_, c) => names.filter((n) => (n === goal && goal !== start ? far + 1 : (hops.get(n) ?? 1)) === c)).filter((c) => c.length > 0);
  const at = new Map<string, At>();
  columns.forEach((c, i) => {
    const near = (n: string) => { const y = ways.flatMap((w) => (w.from === n ? [at.get(w.to)?.[1]] : w.to === n ? [at.get(w.from)?.[1]] : [])).filter((v) => v !== undefined); return y.reduce((a, b) => a + b, 0) / (y.length || 1); };
    [...c].sort((a, b) => near(a) - near(b)).forEach((n, k) => at.set(n, [i * Math.min(210, 760 / columns.length), (k - (c.length - 1) / 2) * 112 + (i % 2 === 1 && c.length === 1 ? 26 : 0)]));
  });
  return at;
}
/** A way between two places, led around what stands between them, and only what lies outside of both. */
export function wayBetween(at: ReadonlyMap<string, At>, from: string, to: string): At[] {
  const [a, b] = [at.get(from)!, at.get(to)!];
  const same = Math.abs(a[0] - b[0]) < 1;
  const [mx, my] = [(a[0] + b[0]) / 2 + (same && Math.abs(a[1] - b[1]) > 120 ? 90 : 0), (a[1] + b[1]) / 2];
  return bezier(a, [(a[0] + mx) / 2 + (mx - a[0]) * 0.17, (a[1] + my) / 2], [(b[0] + mx) / 2 + (mx - b[0]) * 0.17, (b[1] + my) / 2], b, 90).filter(([x, y]) => [from, to].every((n) => { const [cx, cy] = at.get(n)!; return Math.abs(x - cx) > nameWidth(n) / 2 + 10 || Math.abs(y - cy) > 31; }));
}

export function shortest(s: MoreOf<'shortest'>): Sheet {
  const sheet = new Sheet();
  const names = [...new Set([s.start, ...s.ways.flatMap((w) => [w.from, w.to]), s.end])].slice(0, 12);
  const ways = s.ways.filter((w) => names.includes(w.from) && names.includes(w.to) && w.from !== w.to);
  const best = cheapest(ways, s.start, s.end);
  const size = nameWidth;
  const at = standing(names, ways, s.start, s.end);
  const on = (w: { from: string; to: string }) => best !== undefined && best.path.some((n, i) => i > 0 && ((best.path[i - 1] === w.from && n === w.to) || (best.path[i - 1] === w.to && n === w.from)));
  names.forEach((n) => sheet.part(() => {
    const [x, y] = at.get(n)!;
    const lit = best?.path.includes(n) === true;
    const end = n === s.start || n === s.end;
    sheet.chip(x, y, size(n), 40, { r: 20, reach: 18, strong: 0.62, tone: lit ? 'sea' : 'ink', ...(end ? { fill: (n === s.start ? 'ink' : 'sea') as Tone } : {}) });
    sheet.text(x, y, n, { size: 16, weight: 630, tone: end ? 'paper' : 'ink', clear: false });
  }));
  ways.forEach((w) => sheet.part(() => {
    const line = wayBetween(at, w.from, w.to);
    if (line.length < 2) return;
    const lit = on(w);
    sheet.row(line, { size: lit ? 0.82 : 0.34, tone: lit ? 'sea' : 'ink' });
    const mid = line[Math.floor(line.length * 0.46)];
    sheet.text(mid[0], mid[1], number(w.cost), { size: 15, weight: lit ? 680 : 560, tone: lit ? 'ink' : 'soft' });
  }));
  if (best !== undefined) sheet.part(() => runner(sheet, best.path.map((n) => at.get(n)!), 0.8));
  const low = Math.max(...[...at.values()].map((p) => p[1]));
  const mid = Math.max(...[...at.values()].map((p) => p[0])) / 2;
  sheet.part(() => sheet.text(mid, low + 66, best === undefined ? `No way leads from ${s.start} to ${s.end}` : `Shortest way: ${number(best.cost)}${s.unit === '' ? '' : ` ${s.unit}`} in ${best.path.length - 1} ${best.path.length === 2 ? 'step' : 'steps'}`, { size: 18, weight: 630 }));
  return sheet;
}

const GROWS: Record<string, readonly [string, (n: number) => number]> = {
  '1': ['1', () => 1], logn: ['log n', (n) => Math.log2(Math.max(1, n))], sqrtn: ['√n', Math.sqrt], n: ['n', (n) => n], nlogn: ['n log n', (n) => n * Math.log2(Math.max(1, n))],
  n2: ['n²', (n) => n * n], n3: ['n³', (n) => n ** 3], '2n': ['2ⁿ', (n) => 2 ** n], 'n!': ['n!', (n) => { let f = 1; for (let i = 2; i <= n; i++) f *= i; return n % 1 === 0 ? f : f * (Math.floor(n) + 1) ** (n % 1); }],
};
const growOf = (text: string) => GROWS[text.toLowerCase().replace(/^o\((.*)\)$/, '$1').replace(/[\s^·*()]|log2(?=n)/g, (m) => (m === 'log2' ? 'log' : '')).replace('²', '2').replace('³', '3').replace('ⁿ', 'n').replace('√', 'sqrt')];
export function growth(s: MoreOf<'growth'>): Sheet {
  const sheet = new Sheet();
  const all = [...new Set(s.show.map(growOf).filter((g) => g !== undefined))];
  const kinds = (all.length > 0 ? all : [GROWS.n, GROWS.n2]).sort((a, b) => a[1](30) - b[1](30));
  const [X, Y] = [20, 60];
  const at = frame(sheet, [0, X], [0, Y], { xName: 'how much there is (n)', yName: 'steps' });
  kinds.forEach(([name, f], i) => sheet.part(() => {
    const tone: Tone = i === 0 ? 'sea' : i % 3 === 2 ? 'soft' : 'ink';
    const line: At[] = [];
    for (let n = 0; n <= X && f(n) <= Y; n += 0.1) line.push([at.x(n), at.y(f(n))]);
    const [ex, ey] = line[line.length - 1];
    sheet.row(line, { size: i === 0 ? 0.92 : 0.66, tone, every: 7, flow: true });
    const out = ey < 12;
    sheet.text(ex + (out ? 0 : 34), out ? -16 - (i % 2) * 22 : ey, name, { size: 17, weight: 650, anchor: out ? 'middle' : 'start' });
  }));
  sheet.part(() => sheet.live([0, 0, at.w, at.h], (t, pen) => { const n = (t * 2.2) % (X + 4); if (n <= X) for (const [, f] of kinds) if (f(n) <= Y) pen(at.x(n), at.y(f(n)), 1.6, 'sea'); }));
  const say = (v: number) => (v < 1e12 ? number(Math.round(v)) : 'more than anyone can wait for');
  sheet.part(() => kinds.forEach(([name, f], i) => { const y = at.h + 86 + i * 24; sheet.text(96, y, name, { size: 16, weight: 640, anchor: 'end' }); sheet.row([[110, y], [150, y]], { size: 0.24, tone: 'soft' }); sheet.text(162, y, `${say(f(1000))}${i === 0 ? ' steps for 1,000 things' : ''}`, { size: 16, anchor: 'start', tone: 'soft' }); }));
  return sheet;
}

export function recursion(s: MoreOf<'recursion'>): Sheet {
  const sheet = new Sheet();
  // ponytail: at most 41 calls are drawn; a larger n is made smaller until they fit.
  const count = (c: Call): number => 1 + c.calls.reduce((a, k) => a + count(k), 0);
  let n = Math.round(s.n);
  let root = calls(n, s.less, s.stop, s.join);
  while (count(root) > 41) root = calls(--n, s.less, s.stop, s.join);
  const name = (c: Call) => `${s.name}(${c.n})`;
  const [step, rowH] = [Math.max(64, width(`${s.name}(${n})`, 16, 620) + 26), 78];
  const at = new Map<Call, At>();
  const [walk, seen] = [[] as At[], new Map<number, number>()];
  let next = 0;
  const lay = (c: Call, deep: number): number => { const x = c.calls.length === 0 ? next++ * step : c.calls.map((k) => lay(k, deep + 1)).reduce((a, v, _, l) => a + v / l.length, 0); at.set(c, [x, deep * rowH]); return x; };
  lay(root, 0);
  const draw = (c: Call, up?: Call): void => {
    const [x, y] = at.get(c)!;
    const again = seen.has(c.n) && c.calls.length > 0;
    seen.set(c.n, (seen.get(c.n) ?? 0) + 1);
    walk.push([x, y - 26]);
    sheet.part(() => {
      if (up !== undefined) { const [ux, uy] = at.get(up)!; sheet.row(bezier([ux, uy + 34], [ux, uy + 54], [x, y - 44], [x, y - 22], 24), { size: 0.4, tone: again ? 'soft' : 'sea', flow: true }); }
      if (up === undefined) sheet.chip(x, y, width(name(c), 16, 640) + 26, 34, { fill: 'ink', reach: 18 });
      sheet.text(x, y, name(c), { size: 16, weight: 640, tone: up === undefined ? 'paper' : again ? 'soft' : 'ink', clear: up !== undefined });
      sheet.text(x, y + 25, number(c.gives), { size: 14, weight: 640, tone: 'sea' });
    });
    for (const k of c.calls) { draw(k, c); walk.push([x, y - 26]); }
  };
  draw(root);
  sheet.part(() => runner(sheet, walk, 0.42));
  const low = Math.max(...[...at.values()].map((p) => p[1]));
  const most = [...seen].filter(([v]) => v > s.stop).sort((a, b) => b[1] - a[1])[0];
  const twice = most !== undefined && most[1] > 1 ? `, and ${s.name}(${most[0]}) is worked out ${most[1]} times` : '';
  sheet.part(() => sheet.text(((next - 1) * step) / 2, low + 66, `${count(root)} calls${twice}`, { size: 17, weight: 620 }));
  return sheet;
}
