// Geometry for drawing a figure, in stage pixels (y down): where labels go,
// the right-angle mark, an angle's arc, and round axis ticks.
export type XY = readonly [number, number];

const sub = (a: XY, b: XY): XY => [a[0] - b[0], a[1] - b[1]];
const unit = ([x, y]: XY): XY => {
  const l = Math.hypot(x, y) || 1;
  return [x / l, y / l];
};
/** One decimal, and never "-0". */
export const px = (n: number): string => String(Math.round(n * 10) / 10 || 0);

/** A side's label: off its midpoint, on the side away from `inside` (the
 * figure's middle), so it never sits on its own line or inside the shape.
 * Beside an upright side the label also clears half its own width. */
export function labelSpot(a: XY, b: XY, inside: XY, gap: number, halfWidth = 0): XY {
  const mid: XY = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const [dx, dy] = unit(sub(b, a));
  const [ix, iy] = sub(inside, mid);
  const [nx, ny] = -dy * ix + dx * iy > 0 ? [dy, -dx] : [-dy, dx];
  const clear = gap + Math.abs(nx) * halfWidth;
  return [mid[0] + nx * clear, mid[1] + ny * clear];
}

/** The right-angle mark at `at`: a small square along both sides. */
export function rightAngleMark(at: XY, from: XY, to: XY, size: number): XY[] {
  const [ux, uy] = unit(sub(from, at));
  const [vx, vy] = unit(sub(to, at));
  return [
    [at[0] + ux * size, at[1] + uy * size],
    [at[0] + (ux + vx) * size, at[1] + (uy + vy) * size],
    [at[0] + vx * size, at[1] + vy * size],
  ];
}

/** An angle's arc between its two sides (the inner angle), as an SVG path,
 * and where its label sits: on the bisector, just outside the arc. */
export function angleArc(at: XY, from: XY, to: XY, r: number): { path: string; label: XY } {
  const u = unit(sub(from, at));
  const v = unit(sub(to, at));
  const sweep = u[0] * v[1] - u[1] * v[0] > 0 ? 1 : 0;
  const [bx, by] = unit([u[0] + v[0], u[1] + v[1]]);
  const start = `${px(at[0] + u[0] * r)} ${px(at[1] + u[1] * r)}`;
  const end = `${px(at[0] + v[0] * r)} ${px(at[1] + v[1] * r)}`;
  return {
    path: `M ${start} A ${r} ${r} 0 0 ${sweep} ${end}`,
    label: [at[0] + bx * (r + 14), at[1] + by * (r + 14)],
  };
}

/** A round tick step (1, 2 or 5 × 10ⁿ) giving about `target` ticks. */
export function niceStep(span: number, target = 6): number {
  const raw = Math.max(span, 1e-9) / target;
  const mag = 10 ** Math.floor(Math.log10(raw));
  return [1, 2, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? 10 * mag;
}
