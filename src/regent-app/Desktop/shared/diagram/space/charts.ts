// Numbers in space: columns on a floor and points by three measures.
import { type Dot, line, type Part, scene, type Scene, type V, type Word } from './scene';
import { skin } from './skin';
import { solid } from './solid';

/** Columns standing on a floor: two things decide how high each one is. */
export function bars3d({ rows, columns, values }: { rows: string[]; columns: string[]; values: number[][] }): Scene {
  const [nx, nz] = [columns.length, rows.length];
  const cell = 1.7 / Math.max(nx, nz);
  const top = Math.max(...values.flat(), 1e-9);
  const parts: Part[] = [];
  const words: Word[] = [];
  let best = { v: -Infinity, i: 0 };
  rows.forEach((_, j) =>
    columns.forEach((__, i) => {
      const v = Math.max(0, values[j]?.[i] ?? 0);
      const h = Math.max(0.03, (v / top) * 1.02);
      if (v > best.v) best = { v, i: parts.length };
      parts.push({ shape: 'box', size: [cell * 0.62, h, cell * 0.62], at: [(i - (nx - 1) / 2) * cell, h / 2 - 0.52, (j - (nz - 1) / 2) * cell] });
    }),
  );
  parts[best.i] = { ...parts[best.i], tone: 'sea' };
  const b = parts[best.i];
  words.push({ at: [b.at![0], b.at![1] + b.size[1] / 2 + 0.11, b.at![2]], text: String(best.v), weight: 680, size: 20 });
  columns.forEach((c, i) => words.push({ at: [(i - (nx - 1) / 2) * cell, -0.62, (nz / 2) * cell + 0.1], text: c, size: 15, tone: 'soft' }));
  rows.forEach((r, j) => words.push({ at: [(-nx / 2) * cell - 0.1, -0.62, (j - (nz - 1) / 2) * cell], text: r, size: 15, tone: 'soft' }));
  return scene({
    dots: parts.flatMap((p, i) => skin(p, Math.max(0.046, cell * 0.124), i)),
    solids: parts.map((p, i) => ({ part: i, hit: solid(p) })),
    words,
    pitch: 0.5,
    yaw: 0.62,
  });
}

/** Things placed by three measures at once. */
export function scatter3d({
  axes,
  points: given,
}: {
  axes: readonly [string, string, string];
  points: readonly { label?: string; x: number; y: number; z: number; mark?: boolean }[];
}): Scene {
  const S = 0.72;
  // Whatever the values are, they fill the same room.
  const fit = (k: 'x' | 'y' | 'z') => { const all = given.map((p) => p[k]); const [a, b] = [Math.min(...all), Math.max(...all)]; return (v: number) => 0.12 + (0.76 * (v - a)) / (b - a || 1); };
  const [fx, fy, fz] = [fit('x'), fit('y'), fit('z')];
  const points = given.map((p) => ({ ...p, x: fx(p.x), y: fy(p.y), z: fz(p.z) }));
  const dots: Dot[] = [
    ...line([-S, -S, -S], [S, -S, -S], 0.05, 0.9, 'soft'),
    ...line([-S, -S, -S], [-S, S, -S], 0.05, 0.9, 'soft'),
    ...line([-S, -S, -S], [-S, -S, S], 0.05, 0.9, 'soft'),
  ];
  for (let i = 1; i <= 9; i++) for (let j = 1; j <= 9; j++) dots.push({ at: [-S + (i * 2 * S) / 9, -S, -S + (j * 2 * S) / 9], s: 0.4, tone: 'soft' });
  const words: Word[] = [
    { at: [S + 0.1, -S, -S], text: axes[0], tone: 'soft', size: 15 },
    { at: [-S, S + 0.1, -S], text: axes[1], tone: 'soft', size: 15 },
    { at: [-S, -S, S + 0.12], text: axes[2], tone: 'soft', size: 15 },
  ];
  points.forEach((p, i) => {
    const at: V = [-S + p.x * 2 * S, -S + p.y * 2 * S, -S + p.z * 2 * S];
    dots.push(
      ...skin({ shape: 'ball', size: [0.14, 0.14, 0.14], at, tone: p.mark ? 'sea' : 'ink' }, 0.026, i),
      ...line([at[0], -S, at[2]], [at[0], at[1] - 0.09, at[2]], 0.045, 0.6, 'soft'),
    );
    if (p.label !== undefined) words.push({ at: [at[0], at[1] + 0.14, at[2]], text: p.label, weight: 600 });
  });
  return scene({
    dots,
    words,
    solids: points.map((p, i) => ({
      part: i,
      hit: solid({ shape: 'ball', size: [0.13, 0.13, 0.13], at: [-S + p.x * 2 * S, -S + p.y * 2 * S, -S + p.z * 2 * S] }),
    })),
    pitch: 0.34,
    yaw: 0.55,
  });
}
