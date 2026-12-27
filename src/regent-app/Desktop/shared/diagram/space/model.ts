// Things built from a few shapes, with their parts named, and one shape with
// its measures.
import { line, type Part, scene, type Scene, type Shape, type V, type Word } from './scene';
import { skin } from './skin';
import { solid, within } from './solid';

/** Parts put together, brought to a common size, each with its name beside it. */
export function model(parts: readonly Part[]): Scene {
  const reach = parts.map((p) => {
    const a = p.at ?? [0, 0, 0];
    return [0, 1, 2].map((k) => [a[k] - p.size[k] / 2, a[k] + p.size[k] / 2] as const);
  });
  const lo = [0, 1, 2].map((k) => Math.min(...reach.map((r) => r[k][0])));
  const hi = [0, 1, 2].map((k) => Math.max(...reach.map((r) => r[k][1])));
  const mid = [0, 1, 2].map((k) => (lo[k] + hi[k]) / 2);
  const scale = 2.15 / Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]);
  const fit = parts.map((p): Part => {
    const a = p.at ?? [0, 0, 0];
    return {
      ...p,
      at: [(a[0] - mid[0]) * scale, (a[1] - mid[1]) * scale, (a[2] - mid[2]) * scale],
      size: [p.size[0] * scale, p.size[1] * scale, p.size[2] * scale],
    };
  });
  const start = 0.6;
  const across = (p: Part) => p.at![0] * Math.cos(start) + p.at![2] * Math.sin(start);
  let turn = 1;
  return scene({
    dots: fit.flatMap((p, i) =>
      skin(p, 0.05, i).filter(
        ({ at: [x, y, z], n = [0, 0, 0] }) =>
          !fit.some((q, j) => j !== i && !q.clear && within(q, [x + n[0] * 0.02, y + n[1] * 0.02, z + n[2] * 0.02])),
      ),
    ),
    solids: fit.flatMap((p, i) => (p.clear ? [] : [{ part: i, hit: solid(p) }])),
    // Names stand left and right, where their part is, and take turns in the middle.
    words: fit.flatMap((p): Word[] => {
      if (p.label === undefined) return [];
      const x = across(p);
      const side = Math.abs(x) > 0.16 ? (x > 0 ? 1 : -1) : (turn = -turn) > 0 ? 1 : -1;
      return [
        {
          at: p.at!,
          text: p.label,
          weight: 620,
          side,
          half:
            (p.shape === 'box' ? Math.hypot(p.size[0], p.size[2]) : Math.max(p.size[0], p.size[2])) *
            (p.shape === 'cone' || p.shape === 'pyramid' ? 0.22 : 0.42),
        },
      ];
    }),
    reach: Math.max(
      ...fit.map((p) => Math.hypot(p.at![0], p.at![2]) + Math.hypot(p.size[0], p.size[2]) / (p.shape === 'box' || p.shape === 'pyramid' ? 2 : 2.83)),
    ),
    pitch: 0.3,
  });
}

/** One body with its measures written on it. */
export function body({ shape, size, names }: { shape: Shape; size: V; names?: { r?: string; w?: string; h?: string; d?: string } }): Scene {
  const all = model([{ shape, size }]);
  const k = 2.15 / Math.hypot(...size);
  const [w, h, d] = [size[0] * k, size[1] * k, size[2] * k];
  const round = shape !== 'box' && shape !== 'pyramid';
  const mark = (a: V, b: V, text: string, push: V) => {
    all.dots.push(...line(a, b, 0.052, 1.35, 'sea'));
    all.words.push({ at: [(a[0] + b[0]) / 2 + push[0], (a[1] + b[1]) / 2 + push[1], (a[2] + b[2]) / 2 + push[2]], text, weight: 660, size: 20 });
  };
  // Where a round body ends at the right, as it is first seen.
  const [rx, rz] = [Math.cos(all.yaw), Math.sin(all.yaw)];
  const lid = shape === 'cylinder' ? h / 2 + 0.014 : shape === 'ball' ? 0 : -h / 2 - 0.014;
  if (names?.r !== undefined) mark([0, lid, 0], [(w / 2) * rx, lid, (w / 2) * rz], names.r, [0, 0.12, 0]);
  if (names?.h !== undefined) {
    const [x, z] = round ? [(w / 2 + 0.12) * rx, (w / 2 + 0.12) * rz] : [w / 2 + 0.09, d / 2 + 0.09];
    mark([x, -h / 2, z], [x, h / 2, z], names.h, round ? [0.2 * rx, 0, 0.2 * rz] : [0.12, 0, 0.12]);
  }
  if (names?.w !== undefined) mark([-w / 2, -h / 2 - 0.02, d / 2 + 0.12], [w / 2, -h / 2 - 0.02, d / 2 + 0.12], names.w, [0, -0.11, 0.06]);
  if (names?.d !== undefined) mark([-w / 2 - 0.12, -h / 2 - 0.02, d / 2], [-w / 2 - 0.12, -h / 2 - 0.02, -d / 2], names.d, [-0.06, -0.11, 0]);
  return all;
}
