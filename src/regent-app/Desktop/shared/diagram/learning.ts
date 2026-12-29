// Machine learning small enough to run while it is drawn: each picture shows
// what the method really does with the numbers it was given.

export interface Spot { x: number; y: number }
export interface Marked extends Spot { group: string }
const apart = (a: Spot, b: Spot) => Math.hypot(a.x - b.x, a.y - b.y);
/** Both ways as long as each other, so that metres and years weigh the same. */
export function evened<T extends Spot>(all: readonly T[]): (p: Spot) => Spot {
  const ends = (v: number[]) => [Math.min(...v), Math.max(...v) - Math.min(...v) || 1] as const;
  const [[x0, xw], [y0, yw]] = [ends(all.map((p) => p.x)), ends(all.map((p) => p.y))];
  return (p) => ({ x: (p.x - x0) / xw, y: (p.y - y0) / yw });
}

/** Where gradient descent stands after each step. */
export function descend(f: (x: number) => number, start: number, rate: number, steps: number): number[] {
  const at = [start];
  for (let i = 0; i < steps; i++) {
    const x = at[at.length - 1];
    const next = x - (rate * (f(x + 1e-4) - f(x - 1e-4))) / 2e-4;
    if (!Number.isFinite(next) || Math.abs(next) > 1e6) break;
    at.push(next);
  }
  return at;
}

/** k-means: the middles after every round, and the group of each point at the end. */
export function kmeans(points: readonly Spot[], k: number): { rounds: Spot[][]; group: number[] } {
  const even = evened(points);
  const at = points.map(even);
  // The first middle is the first point, each next one the farthest from all so far.
  const middles = [at[0]];
  while (middles.length < Math.min(k, points.length)) middles.push(at.reduce((a, b) => (Math.min(...middles.map((m) => apart(m, b))) > Math.min(...middles.map((m) => apart(m, a))) ? b : a)));
  const near = (p: Spot, all: readonly Spot[]) => all.reduce((b, m, i) => (apart(m, p) < apart(all[b], p) ? i : b), 0);
  const rounds = [[...middles]];
  for (let round = 0; round < 12; round++) {
    const old = rounds[rounds.length - 1];
    const next = old.map((m, i) => { const own = at.filter((p) => near(p, old) === i); return own.length === 0 ? m : { x: own.reduce((a, p) => a + p.x, 0) / own.length, y: own.reduce((a, p) => a + p.y, 0) / own.length }; });
    if (next.every((m, i) => apart(m, old[i]) < 1e-6)) break;
    rounds.push(next);
  }
  const last = rounds[rounds.length - 1];
  // Back into the numbers they came in.
  const [zero, one] = [even({ x: 0, y: 0 }), even({ x: 1, y: 1 })];
  const back = (m: Spot): Spot => ({ x: (m.x - zero.x) / (one.x - zero.x), y: (m.y - zero.y) / (one.y - zero.y) });
  return { rounds: rounds.map((r) => r.map(back)), group: at.map((p) => near(p, last)) };
}

/** The k nearest of all points, and what most of them are. */
export function nearest(points: readonly Marked[], to: Spot, k: number): { near: Marked[]; says: string; votes: number } {
  const even = evened([...points, to as Marked]);
  const near = [...points].sort((a, b) => apart(even(a), even(to)) - apart(even(b), even(to))).slice(0, Math.max(1, Math.round(k)));
  const count = new Map<string, number>();
  for (const p of near) count.set(p.group, (count.get(p.group) ?? 0) + 1);
  const [says, votes] = [...count].sort((a, b) => b[1] - a[1])[0];
  return { near, says, votes };
}

/** Logistic regression: the chance that a point belongs to the first group. */
export function separate(points: readonly Marked[]): { chance: (p: Spot) => number; first: string; right: number } {
  const [even, first] = [evened(points), points[0].group];
  const at = points.map((p) => ({ ...even(p), t: p.group === first ? 1 : 0 }));
  let [a, b, c] = [0, 0, 0];
  const sigmoid = (v: number) => 1 / (1 + Math.exp(-v));
  for (let round = 0; round < 1500; round++) {
    let [da, db, dc] = [0, 0, 0];
    for (const p of at) { const miss = sigmoid(a * p.x + b * p.y + c) - p.t; da += miss * p.x; db += miss * p.y; dc += miss; }
    const by = 3 / at.length;
    [a, b, c] = [a - by * (da + 0.002 * a), b - by * (db + 0.002 * b), c - by * dc];
  }
  const chance = (p: Spot) => { const e = even(p); return sigmoid(a * e.x + b * e.y + c); };
  return { chance, first, right: points.filter((p) => chance(p) > 0.5 === (p.group === first)).length };
}

/** The polynomial of this degree that comes closest to the points. */
export function fitted(points: readonly Spot[], degree: number): (x: number) => number {
  const xs = points.map((p) => p.x);
  const [mid, half] = [(Math.max(...xs) + Math.min(...xs)) / 2, (Math.max(...xs) - Math.min(...xs)) / 2 || 1];
  const n = Math.min(Math.round(degree), points.length - 1) + 1;
  const powers = (x: number) => Array.from({ length: n }, (_, i) => ((x - mid) / half) ** i);
  // Normal equations, solved by elimination; the tiny extra keeps them solvable.
  const m = Array.from({ length: n }, (_, r) => Array.from({ length: n + 1 }, (_, c) => (r === c ? 1e-9 : 0)));
  for (const p of points) { const v = powers(p.x); for (let r = 0; r < n; r++) { for (let c = 0; c < n; c++) m[r][c] += v[r] * v[c]; m[r][n] += v[r] * p.y; } }
  for (let c = 0; c < n; c++) {
    const top = m.slice(c).reduce((b, row, i) => (Math.abs(row[c]) > Math.abs(m[b][c]) ? i + c : b), c);
    [m[c], m[top]] = [m[top], m[c]];
    for (let r = 0; r < n; r++) if (r !== c) { const by = m[r][c] / m[c][c]; for (let k = c; k <= n; k++) m[r][k] -= by * m[c][k]; }
  }
  const w = m.map((row, i) => row[n] / row[i]);
  return (x) => powers(x).reduce((a, v, i) => a + v * w[i], 0);
}
/** How far off it is on points it has not seen: each is left out once. */
export const missOnNew = (points: readonly Spot[], degree: number): number =>
  points.reduce((a, p, i) => a + (fitted(points.filter((_, k) => k !== i), degree)(p.x) - p.y) ** 2, 0) / points.length;

/** The ROC curve from scores, and the area under it. */
export function roc(cases: readonly { score: number; yes: boolean }[]): { line: Spot[]; area: number } {
  const sorted = [...cases].sort((a, b) => b.score - a.score);
  const [yes, no] = [cases.filter((c) => c.yes).length || 1, cases.filter((c) => !c.yes).length || 1];
  const line: Spot[] = [{ x: 0, y: 0 }];
  let [hit, wrong, area] = [0, 0, 0];
  sorted.forEach((c, i) => {
    if (c.yes) hit++; else wrong++;
    // Equal scores are one step, not two.
    if (sorted[i + 1]?.score === c.score) return;
    const [before, now] = [line[line.length - 1], { x: wrong / no, y: hit / yes }];
    area += ((now.x - before.x) * (now.y + before.y)) / 2;
    line.push(now);
  });
  return { line, area };
}

/** Chances from scores; a high temperature evens them out, a low one sharpens them. */
export function softmax(scores: readonly number[], temperature: number): number[] {
  const top = Math.max(...scores);
  const e = scores.map((s) => Math.exp((s - top) / Math.max(temperature, 0.01)));
  const all = e.reduce((a, b) => a + b, 0);
  return e.map((v) => v / all);
}

/** A small filter laid over every place of a picture. */
export function convolve(image: readonly (readonly number[])[], filter: readonly (readonly number[])[]): number[][] {
  const [h, w] = [image.length - filter.length + 1, image[0].length - filter[0].length + 1];
  return Array.from({ length: h }, (_, y) => Array.from({ length: w }, (_, x) => filter.reduce((a, row, j) => a + row.reduce((b, f, i) => b + f * (image[y + j]?.[x + i] ?? 0), 0), 0)));
}

export const ACTIVATE = {
  sigmoid: (v: number) => 1 / (1 + Math.exp(-v)), relu: (v: number) => Math.max(0, v), tanh: Math.tanh, step: (v: number) => (v >= 0 ? 1 : 0), linear: (v: number) => v,
} as const;

/** Value iteration on a map: S start, G goal, # wall, X trap. What each place is worth, and the way from S. */
export function learnWay(map: readonly string[]): { worth: number[][]; way: Spot[] } {
  const at = (x: number, y: number) => map[y]?.[x] ?? '#';
  const MOVES = [[1, 0], [0, 1], [-1, 0], [0, -1]] as const;
  const ends: Record<string, number> = { G: 1, X: -1 };
  let worth = map.map((row) => [...row].map((c) => ends[c] ?? 0));
  const go = (w: number[][], x: number, y: number) => MOVES.map(([a, b]) => (at(x + a, y + b) === '#' ? w[y][x] : w[y + b][x + a]));
  for (let round = 0; round < 80; round++) worth = worth.map((row, y) => row.map((v, x) => (at(x, y) === '#' || ends[at(x, y)] !== undefined ? v : 0.9 * Math.max(...go(worth, x, y)))));
  const y = map.findIndex((r) => r.includes('S'));
  const way: Spot[] = y === -1 ? [] : [{ x: map[y].indexOf('S'), y }];
  while (way.length > 0 && way.length < 80) {
    const p = way[way.length - 1];
    if (ends[at(p.x, p.y)] !== undefined) break;
    const v = go(worth, p.x, p.y);
    const best = v.indexOf(Math.max(...v));
    if (v[best] <= worth[p.y][p.x] * 1.0001) break;
    way.push({ x: p.x + MOVES[best][0], y: p.y + MOVES[best][1] });
  }
  return { worth, way };
}

export interface Twin { letter?: string; count: number; kids: Twin[] }
/** Huffman's tree: the two rarest are joined again and again. */
export function huffman(text: string): { root: Twin; codes: { letter: string; count: number; code: string }[] } {
  const count = new Map<string, number>();
  for (const c of text) count.set(c, (count.get(c) ?? 0) + 1);
  const open: Twin[] = [...count].map(([letter, n]) => ({ letter, count: n, kids: [] }));
  while (open.length > 1) { open.sort((a, b) => b.count - a.count); const [b, a] = [open.pop()!, open.pop()!]; open.push({ count: a.count + b.count, kids: [a, b] }); }
  const codes: { letter: string; count: number; code: string }[] = [];
  const walk = (t: Twin, code: string): void => { if (t.letter !== undefined) codes.push({ letter: t.letter, count: t.count, code: code || '0' }); t.kids.forEach((k, i) => walk(k, code + i)); };
  if (open[0] !== undefined) walk(open[0], '');
  return { root: open[0], codes: codes.sort((a, b) => a.code.length - b.code.length || b.count - a.count) };
}

/** How many letters must change to get from one word to the other, and the way through the table. */
export function editTable(a: string, b: string): { table: number[][]; way: Spot[] } {
  const table = Array.from({ length: a.length + 1 }, (_, y) => Array.from({ length: b.length + 1 }, (_, x) => (y === 0 ? x : x === 0 ? y : 0)));
  const cost = (y: number, x: number) => (a[y - 1] === b[x - 1] ? 0 : 1);
  for (let y = 1; y <= a.length; y++) for (let x = 1; x <= b.length; x++) table[y][x] = Math.min(table[y - 1][x] + 1, table[y][x - 1] + 1, table[y - 1][x - 1] + cost(y, x));
  const way: Spot[] = [{ x: b.length, y: a.length }];
  while (way[0].x + way[0].y > 0) {
    const { x, y } = way[0];
    const from = x > 0 && y > 0 && table[y][x] === table[y - 1][x - 1] + cost(y, x) ? { x: x - 1, y: y - 1 } : y > 0 && table[y][x] === table[y - 1][x] + 1 ? { x, y: y - 1 } : { x: x - 1, y };
    way.unshift(from);
  }
  return { table, way };
}
