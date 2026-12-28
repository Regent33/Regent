// A landscape over x and y, from a formula or from heights.
import { formula } from './formula';
import { type Dot, type Hit, line, scene, type Scene, type Word } from './scene';

/** Its heights are teal. */
export function surface({ z, x, y, values = [[0, 0], [0, 0]] }: { z?: string; x: readonly [number, number]; y: readonly [number, number]; values?: number[][] }): Scene {
  const f = z === undefined ? undefined : formula(z);
  const N = 54;
  const read = (u: number, v: number): number => {
    if (f !== undefined) return f(x[0] + (x[1] - x[0]) * u, y[0] + (y[1] - y[0]) * v);
    const [r, c] = [v * (values.length - 1), u * (values[0].length - 1)];
    const [r0, c0] = [Math.min(values.length - 2, Math.floor(r)), Math.min(values[0].length - 2, Math.floor(c))];
    const at = (j: number, i: number) => values[Math.max(0, j)]?.[Math.max(0, i)] ?? 0;
    const [a, b] = [r - r0, c - c0].map((k) => k * k * (3 - 2 * k)) as [number, number];
    return (at(r0, c0) * (1 - b) + at(r0, c0 + 1) * b) * (1 - a) + (at(r0 + 1, c0) * (1 - b) + at(r0 + 1, c0 + 1) * b) * a;
  };
  const h = Array.from({ length: N + 1 }, (_, j) =>
    Array.from({ length: N + 1 }, (_, i) => {
      const v = read(i / N, j / N);
      return Number.isFinite(v) ? v : 0;
    }),
  );
  const flat = h.flat();
  const [low, top] = [Math.min(...flat), Math.max(...flat)];
  const up = (v: number) => ((v - low) / (top - low || 1) - 0.5) * 0.92;
  const dots: Dot[] = [];
  h.forEach((row, j) =>
    row.forEach((v, i) => {
      const k = (v - low) / (top - low || 1);
      const slope = (a: number | undefined, b: number | undefined) => (up(b ?? v) - up(a ?? v)) * (N / 1.9) * 0.5;
      const [dx, dz] = [slope(row[i - 1], row[i + 1]), slope(h[j - 1]?.[i], h[j + 1]?.[i])];
      const long = Math.hypot(dx, 1, dz);
      dots.push({
        at: [(i / N - 0.5) * 1.9, up(v), (j / N - 0.5) * 1.9],
        n: [-dx / long, 1 / long, -dz / long],
        s: 0.5 + 0.75 * k,
        tone: k > 0.6 ? 'sea' : 'ink',
        back: true,
      });
    }),
  );
  const ground = (px: number, pz: number): number | undefined => {
    const [i, j] = [(px / 1.9 + 0.5) * N, (pz / 1.9 + 0.5) * N];
    if (i < 0 || j < 0 || i > N || j > N) return undefined;
    const [i0, j0] = [Math.min(N - 1, Math.floor(i)), Math.min(N - 1, Math.floor(j))];
    const [a, b] = [i - i0, j - j0];
    return up((h[j0][i0] * (1 - a) + h[j0][i0 + 1] * a) * (1 - b) + (h[j0 + 1][i0] * (1 - a) + h[j0 + 1][i0 + 1] * a) * b);
  };
  // Hidden once the way to the eye goes through the ground.
  const hit: Hit = (o, d) => {
    const long = Math.hypot(...d);
    let side = 0;
    for (let t = 0.07; t < 2.8; t += 0.07) {
      const g = ground(o[0] + (d[0] / long) * t, o[2] + (d[2] / long) * t);
      if (g === undefined) return false;
      const now = Math.sign(o[1] + (d[1] / long) * t - g);
      if (side !== 0 && now !== 0 && now !== side) return true;
      side ||= now;
    }
    return false;
  };
  // Its two sides on the ground, with the names of the axes.
  const base = up(low) - 0.1;
  const words: Word[] =
    z === undefined
      ? []
      : [
          { at: [0, base - 0.1, 1.08], text: `x from ${x[0]} to ${x[1]}`, tone: 'soft', size: 15 },
          { at: [-1.08, base - 0.1, 0], text: `y from ${y[0]} to ${y[1]}`, tone: 'soft', size: 15 },
        ];
  if (z !== undefined)
    dots.push(...line([-1, base, 1], [1, base, 1], 0.06, 0.62, 'soft'), ...line([-1, base, 1], [-1, base, -1], 0.06, 0.62, 'soft'));
  return scene({ dots, words, solids: [{ part: -3, hit }], pitch: 0.56, yaw: 0.7, zoom: 0.8 });
}
