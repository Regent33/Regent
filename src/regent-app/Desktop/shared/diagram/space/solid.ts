// The same shapes as something solid: what stands between a dot and the eye,
// and what lies inside.
import type { Hit, Part, V } from './scene';

/** The same shapes, asked whether they stand between a dot and the eye. */
export function solid({ shape, at = [0, 0, 0], size: [w, h, d] }: Part): Hit {
  const e = 1e-3;
  return (o0, dir) => {
    const o: V = [(o0[0] - at[0]) / (w / 2), (o0[1] - at[1]) / (h / 2), (o0[2] - at[2]) / (d / 2)];
    const v: V = [dir[0] / (w / 2), dir[1] / (h / 2), dir[2] / (d / 2)];
    if (shape === 'ring') return false;
    if (shape === 'box') {
      let [near, far] = [-Infinity, Infinity];
      for (const k of [0, 1, 2] as const) {
        if (Math.abs(v[k]) < 1e-9) {
          if (Math.abs(o[k]) >= 1) return false;
          continue;
        }
        const [a, b] = [(-1 - o[k]) / v[k], (1 - o[k]) / v[k]];
        near = Math.max(near, Math.min(a, b));
        far = Math.min(far, Math.max(a, b));
      }
      return far > near + e && far > e * 40;
    }
    const roots = (a: number, b: number, c: number): number[] => {
      const q = b * b - 4 * a * c;
      return q <= 0 || Math.abs(a) < 1e-9 ? [] : [(-b - Math.sqrt(q)) / (2 * a), (-b + Math.sqrt(q)) / (2 * a)];
    };
    const far = e * 60;
    if (shape === 'ball')
      return roots(v[0] ** 2 + v[1] ** 2 + v[2] ** 2, 2 * (o[0] * v[0] + o[1] * v[1] + o[2] * v[2]), o[0] ** 2 + o[1] ** 2 + o[2] ** 2 - 1).some(
        (t) => t > far,
      );
    const y = (t: number) => o[1] + v[1] * t;
    if (shape === 'cylinder') {
      if (roots(v[0] ** 2 + v[2] ** 2, 2 * (o[0] * v[0] + o[2] * v[2]), o[0] ** 2 + o[2] ** 2 - 1).some((t) => t > far && Math.abs(y(t)) < 1))
        return true;
      return [1, -1].some((s) => {
        const t = (s - o[1]) / (v[1] || 1e-9);
        return t > far && Math.hypot(o[0] + v[0] * t, o[2] + v[2] * t) < 0.985;
      });
    }
    if (shape === 'cone') {
      const [m, q] = [(1 - o[1]) / 2, -v[1] / 2];
      if (
        roots(v[0] ** 2 + v[2] ** 2 - q * q, 2 * (o[0] * v[0] + o[2] * v[2] - m * q), o[0] ** 2 + o[2] ** 2 - m * m).some(
          (t) => t > far && Math.abs(y(t)) < 1,
        )
      )
        return true;
      const t = (-1 - o[1]) / (v[1] || 1e-9);
      return t > far && Math.hypot(o[0] + v[0] * t, o[2] + v[2] * t) < 0.985;
    }
    // A pyramid: inside of all its five faces somewhere on the way.
    let [near, end] = [far, Infinity];
    for (const [nx, ny, nz, c] of [
      [1, 0.5, 0, 0.5],
      [-1, 0.5, 0, 0.5],
      [0, 0.5, 1, 0.5],
      [0, 0.5, -1, 0.5],
      [0, -1, 0, 1],
    ] as const) {
      const [den, dist] = [nx * v[0] + ny * v[1] + nz * v[2], c - (nx * o[0] + ny * o[1] + nz * o[2])];
      if (Math.abs(den) < 1e-9) {
        if (dist <= 0) return false;
        continue;
      }
      if (den > 0) end = Math.min(end, dist / den);
      else near = Math.max(near, dist / den);
    }
    return end > near + e * 30;
  };
}

/** Whether a point lies in a shape, for leaving out skin nobody can see. */
export function within({ shape, at = [0, 0, 0], size: [w, h, d] }: Part, p: V): boolean {
  const [x, y, z] = [(p[0] - at[0]) / (w / 2), (p[1] - at[1]) / (h / 2), (p[2] - at[2]) / (d / 2)];
  if (shape === 'ring' || Math.abs(y) > 1) return false;
  const k = shape === 'cone' || shape === 'pyramid' ? (1 - y) / 2 : 1;
  if (shape === 'box' || shape === 'pyramid') return Math.abs(x) <= k && Math.abs(z) <= k;
  return shape === 'ball' ? Math.hypot(x, y, z) <= 1 : Math.hypot(x, z) <= k;
}
