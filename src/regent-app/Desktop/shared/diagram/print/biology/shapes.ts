// Soft shapes for living things: each tells how far a place lies outside of it.
// They melt into each other, are filled with dots, and get a clean row of dots
// around them, wherever that edge runs.
import type { At, Pen, Sheet, Tone } from '../press';

export type Box = readonly [number, number, number, number];
/** How far outside a place lies; below zero it is inside. */
export type Far = (x: number, y: number) => number;
export const TAU = 2 * Math.PI;

export const oval = (cx: number, cy: number, rx: number, ry = rx, turn = 0): Far => {
  const [c, z] = [Math.cos(turn), Math.sin(turn)];
  return (x, y) => {
    const [px, py] = [((x - cx) * c + (y - cy) * z) / rx, ((y - cy) * c - (x - cx) * z) / ry];
    const [a, b] = [Math.hypot(px, py), Math.hypot(px / rx, py / ry)];
    return b === 0 ? -Math.min(rx, ry) : (a * (a - 1)) / b;
  };
};
/** Legs of a line as plain numbers, and the box around it: what lies far off needs no closer look. */
function legs(line: readonly At[], pad: number) {
  const v = new Float64Array(line.flatMap(([x, y]) => [x, y]));
  const [l, t, r, b] = boxOf(line, pad);
  return { v, n: line.length, off: (x: number, y: number) => Math.hypot(Math.max(l - x, 0, x - r), Math.max(t - y, 0, y - b)) };
}
/** Beyond this many px only the sign and a rough distance matter. */
const CLOSE = 34;
/** A pipe along a line; it may get thicker or thinner on its way (0 to 1). */
export const tube = (line: readonly At[], r: number | ((k: number) => number)): Far => {
  const { v, n, off } = legs(line, typeof r === 'number' ? r : Math.max(...Array.from({ length: 11 }, (_, i) => r(i / 10))));
  return (x, y) => {
    const far = off(x, y);
    if (far > CLOSE) return far;
    let best = Infinity;
    for (let i = 1; i < n; i++) {
      const [ax, ay] = [v[2 * i - 2], v[2 * i - 1]];
      const [dx, dy] = [v[2 * i] - ax, v[2 * i + 1] - ay];
      const k = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
      const d = Math.sqrt((x - ax - dx * k) ** 2 + (y - ay - dy * k) ** 2) - (typeof r === 'number' ? r : r((i - 1 + k) / (n - 1)));
      if (d < best) best = d;
    }
    return best;
  };
};
/** What a closed line goes around. */
export const blob = (line: readonly At[]): Far => {
  const { v, n, off } = legs(line, 0);
  return (x, y) => {
    const far = off(x, y);
    if (far > CLOSE) return far;
    let [best, hit] = [Infinity, false];
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const [ax, ay, bx, by] = [v[2 * i], v[2 * i + 1], v[2 * j], v[2 * j + 1]];
      const [dx, dy] = [bx - ax, by - ay];
      const k = Math.min(1, Math.max(0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
      const d = (x - ax - dx * k) ** 2 + (y - ay - dy * k) ** 2;
      if (d < best) best = d;
      if (ay > y !== by > y && x < (dx * (y - ay)) / dy + ax) hit = !hit;
    }
    return hit ? -Math.sqrt(best) : Math.sqrt(best);
  };
};
/** Shapes that melt into each other where they come within `k`. */
export const melt = (k: number, ...all: readonly Far[]): Far => (x, y) => {
  let a = all[0](x, y);
  for (let i = 1; i < all.length; i++) { const b = all[i](x, y); const h = Math.max(k - Math.abs(a - b), 0) / (k || 1); a = Math.min(a, b) - (h * h * k) / 4; }
  return a;
};
export const cut = (a: Far, ...holes: readonly Far[]): Far => (x, y) => { let d = a(x, y); for (const h of holes) if (d < CLOSE) d = Math.max(d, -h(x, y)); return d; };
export const both = (...all: readonly Far[]): Far => (x, y) => { let d = -Infinity; for (const f of all) if (d < CLOSE) d = Math.max(d, f(x, y)); return d; };

/** A soft line through points; closed, it comes back to the first. */
export function curve(points: readonly At[], closed = false, per = 10): At[] {
  const n = points.length;
  const p = (i: number) => (closed ? points[((i % n) + n) % n] : points[Math.min(n - 1, Math.max(0, i))]);
  const out: At[] = [];
  for (let i = 0; i < (closed ? n : n - 1); i++) for (let j = 0; j < per; j++) {
    const [a, b, c, d, t] = [p(i - 1), p(i), p(i + 1), p(i + 2), j / per];
    const at = (k: 0 | 1) => 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3);
    out.push([at(0), at(1)]);
  }
  out.push(closed ? out[0] : points[n - 1]);
  return out;
}
export const ring = (cx: number, cy: number, rx: number, ry = rx, turn = 0, from = 0, to = TAU, many = 60): At[] => Array.from({ length: many + 1 }, (_, i) => {
  const a = from + ((to - from) * i) / many;
  const [x, y] = [rx * Math.cos(a), ry * Math.sin(a)];
  return [cx + x * Math.cos(turn) - y * Math.sin(turn), cy + x * Math.sin(turn) + y * Math.cos(turn)];
});
export const boxOf = (line: readonly At[], pad = 0): Box => [Math.min(...line.map((p) => p[0])) - pad, Math.min(...line.map((p) => p[1])) - pad, Math.max(...line.map((p) => p[0])) + pad, Math.max(...line.map((p) => p[1])) + pad];

/** The lines that run along the edge of a shape, found square by square. */
export function edge(f: Far, [l, t, r, b]: Box, step = 5): At[][] {
  const [nx, ny] = [Math.ceil((r - l) / step), Math.ceil((b - t) / step)];
  // Far from the edge nothing changes for a while: those places need no look.
  const v = Array.from({ length: ny + 1 }, (_, j) => {
    const row = new Float64Array(nx + 1);
    for (let i = 0; i <= nx;) { const d = f(l + i * step, t + j * step) || 1e-9; const end = i + 1 + Math.floor((Math.abs(d) * 0.5) / step); row.fill(d, i, end); i = end; }
    return row;
  });
  const spot = new Map<string, At>();
  const ties = new Map<string, string[]>();
  const cross = (i: number, j: number, down: boolean): string[] => {
    const [p, q] = [v[j][i], down ? v[j + 1][i] : v[j][i + 1]];
    if (p > 0 === q > 0) return [];
    const [key, k] = [`${i} ${j} ${down}`, p / (p - q)];
    spot.set(key, [l + (i + (down ? 0 : k)) * step, t + (j + (down ? k : 0)) * step]);
    return [key];
  };
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const met = [...cross(i, j, false), ...cross(i + 1, j, true), ...cross(i, j + 1, false), ...cross(i, j, true)];
    for (let k = 0; k + 1 < met.length; k += 2) for (const [a, c] of [[met[k], met[k + 1]], [met[k + 1], met[k]]]) ties.set(a, [...(ties.get(a) ?? []), c]);
  }
  const out: At[][] = [];
  const done = new Set<string>();
  // Open lines first, from their ends, then the closed ones.
  for (const start of [...ties.keys()].sort((a, c) => ties.get(a)!.length - ties.get(c)!.length)) {
    if (done.has(start)) continue;
    const way: string[] = [];
    for (let at: string | undefined = start; at !== undefined; at = ties.get(at)!.find((k) => !done.has(k))) { done.add(at); way.push(at); }
    if (way.length < 4) continue;
    const line = way.map((k) => spot.get(k)!);
    out.push(ties.get(way[way.length - 1])!.includes(start) ? [...line, line[0]] : line);
  }
  return out;
}

/** Where along a line one is, from 0 at its start to 1 at its end. */
export function along(line: readonly At[]): (k: number) => At {
  const far = [0];
  for (let i = 1; i < line.length; i++) far.push(far[i - 1] + Math.hypot(line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]));
  const all = far[far.length - 1];
  return (k) => {
    const want = Math.min(1, Math.max(0, k)) * all;
    let [lo, hi] = [0, far.length - 1];
    while (hi - lo > 1) { const mid = (lo + hi) >> 1; if (far[mid] <= want) lo = mid; else hi = mid; }
    const q = (want - far[lo]) / (far[hi] - far[lo] || 1);
    return [line[lo][0] + (line[hi][0] - line[lo][0]) * q, line[lo][1] + (line[hi][1] - line[lo][1]) * q];
  };
}
export const longOf = (line: readonly At[]): number => line.slice(1).reduce((a, p, i) => a + Math.hypot(p[0] - line[i][0], p[1] - line[i][1]), 0);

/** Dots that belong together and can be put down anywhere, turned and at any size. */
export type Grains = (readonly [number, number, number])[];
export function grains(f: Far, [l, t, r, b]: Box, size: number | ((d: number, x: number, y: number) => number), pad = 0, pitch = 8): Grains {
  const out: Grains = [];
  for (let y = Math.ceil(t / pitch) * pitch; y <= b; y += pitch) for (let x = Math.ceil(l / pitch) * pitch; x <= r; x += pitch) {
    const d = f(x, y);
    if (d > -pad) { x += pitch * Math.max(0, Math.floor(((d + pad) * 0.5) / pitch)); continue; }
    const s = typeof size === 'number' ? size : size(-d, x, y);
    if (s > 0.03) out.push([x, y, s]);
  }
  return out;
}
export const beads = (line: readonly At[], size: number, every = 7): Grains => {
  const [at, n] = [along(line), Math.max(1, Math.round(longOf(line) / every))];
  return Array.from({ length: n + 1 }, (_, i) => { const [x, y] = at(i / n); return [x, y, size] as const; });
};
export const stamp = (pen: Pen, all: Grains, x = 0, y = 0, tone: Tone = 'ink', turn = 0, k = 1, bold = 1): void => {
  const [c, z] = [Math.cos(turn) * k, Math.sin(turn) * k];
  for (const [gx, gy, s] of all) pen(x + gx * c - gy * z, y + gx * z + gy * c, s * bold, tone);
};
/** A small round thing: rings of dots, as a square grid would make it blocky. */
export const round = (r: number, size: number, gap = 7): Grains => {
  const rings = Math.max(1, Math.round(r / gap));
  return [[0, 0, size], ...Array.from({ length: rings }, (_, i) => (r * (i + 1)) / rings).flatMap((q): Grains => { const n = Math.max(5, Math.round((TAU * q) / gap)); return Array.from({ length: n }, (_, j) => [q * Math.cos((j * TAU) / n), q * Math.sin((j * TAU) / n), size] as const); })];
};
/** The sheet itself as a pen, for what stands still. */
export const onto = (sheet: Sheet): Pen => (x, y, size, tone) => sheet.dot(x, y, size, tone);

interface Look { tone?: Tone; /** The row around it; 0: none. */ rim?: number; every?: number; /** The dots in it. */ fill?: number | ((d: number, x: number, y: number) => number); inner?: Tone; pad?: number; pitch?: number; flow?: boolean }
/** A shape with its edge as a row of dots and a field of dots in it. */
export function body(sheet: Sheet, f: Far, box: Box, { tone = 'ink', rim = 0.62, every = 7, fill = 0, inner = tone, pad = rim > 0 ? 6 : 0, pitch = 8, flow = false }: Look = {}): void {
  if (fill !== 0) stamp(onto(sheet), grains(f, box, fill, pad, pitch), 0, 0, inner);
  // Slivers where two shapes just touch are left out.
  if (rim > 0) for (const line of edge(f, box)) if (longOf(line) > 26) sheet.row(line, { size: rim, tone, every, flow });
}
/** Something that splits in two, again and again, as long as its ends are `within`. */
export function branches(from: At, turn: number, long: number, levels: number, spread: number, shrink: number, seed: number, within: (x: number, y: number) => boolean = () => true): { line: At[]; level: number; last: boolean; way: At[] }[] {
  const grow = (at: At, a: number, l: number, level: number, way: At[]): { line: At[]; level: number; last: boolean; way: At[] }[] => {
    const b = a + (noise(at[0] + level, seed + 1) - 0.5) * 0.3;
    const to: At = [at[0] + Math.cos(b) * l, at[1] + Math.sin(b) * l];
    if (!within(...to)) return [];
    const all = [...way, to];
    const kids = level + 1 >= levels ? [] : [-1, 1].flatMap((side) => grow(to, b + side * spread * (0.8 + 0.4 * noise(to[1], seed + side)), l * shrink, level + 1, all));
    return [{ line: [at, to], level, last: kids.length === 0, way: all }, ...kids];
  };
  return grow(from, turn, long, 0, [from]);
}
/** The same noise every time, from 0 to 1. */
export const noise = (i: number, seed = 0): number => { const v = Math.sin(i * 127.1 + seed * 311.7) * 43758.5453; return v - Math.floor(v); };
export const smooth = (k: number): number => { const c = Math.min(1, Math.max(0, k)); return c * c * (3 - 2 * c); };
/** From 0 to 1 while `t` goes from `a` to `b`, softly. */
export const during = (t: number, a: number, b: number): number => smooth((t - a) / (b - a));
export const mix = (a: At, b: At, k: number): At => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
/** Something small that floats around its place, each in its own way. */
export const drift = (i: number, t: number, far: number): At => [far * (Math.sin(t * (0.5 + noise(i, 1) * 0.6) + noise(i, 2) * TAU) + 0.4 * Math.sin(t * 1.7 + i)), far * (Math.cos(t * (0.5 + noise(i, 3) * 0.6) + noise(i, 4) * TAU) + 0.4 * Math.cos(t * 1.9 + i * 2))];
