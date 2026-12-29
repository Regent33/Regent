// What the graph is printed with. A link is a row of dots. A memory is a ball
// of them, like Regent's face: lit from the top left, where the dots stand
// apart, and melting together in its shade. The map and the marks in the lists
// use the same ball.

/** [x, y, radius] of each dot of a ball of radius `r` around 0,0. `tone` 1 is
 * full; a lower one shrinks every dot, so the ball sinks into the paper. */
export function ball(r: number, tone = 1): [number, number, number][] {
  if (r < 5) return [[0, 0, r * 0.86 * tone]];
  // Rings, not a grid: the outline stays round however small the ball is.
  const rings = Math.max(2, Math.round(r / Math.max(2.5, Math.min(3.9, r * 0.23)) - 0.35));
  const pitch = r / (rings + 0.42);
  // In the shade the dots have run together: a calm ground for the sign.
  const dots: [number, number, number][] = [[r * 0.13, r * 0.13, r * 0.56 * tone * tone]];
  for (let ring = 0; ring <= rings; ring++) {
    const count = ring === 0 ? 1 : Math.round(ring * 6.1);
    for (let k = 0; k < count; k++) {
      const turn = ((k + (ring % 2) / 2) / count) * 2 * Math.PI;
      const [x, y] = [Math.cos(turn) * ring * pitch, Math.sin(turn) * ring * pitch];
      const shade = Math.min(1, Math.hypot(x + r * 0.62, y + r * 0.62) / (r * 0.72));
      const size = pitch * (ring === rings ? 0.44 : 0.62) * (0.24 + 0.76 * shade) * tone;
      dots.push([x, y, size]);
    }
  }
  return dots;
}

const paths = new Map<number, Path2D>();
/** The same, ready to fill; kept for every half pixel and a few tones. */
export function ballPath(r: number, tone: number): Path2D {
  const [half, step] = [Math.round(r * 2), Math.round(tone * 12)];
  const key = half * 16 + step;
  let path = paths.get(key);
  if (path === undefined) {
    path = new Path2D();
    for (const [x, y, size] of ball(half / 2, step / 12)) {
      path.moveTo(x + size, y);
      path.arc(x, y, size, 0, Math.PI * 2);
    }
    paths.set(key, path);
  }
  return path;
}

/** One SVG path of the 16 px ball that stands in the lists and the key. */
export const MARK = ball(8)
  .map(([x, y, s]) => `M${(x - s).toFixed(2)} ${y.toFixed(2)}a${s.toFixed(2)} ${s.toFixed(2)} 0 1 0 ${(2 * s).toFixed(2)} 0a${s.toFixed(2)} ${s.toFixed(2)} 0 1 0 ${(-2 * s).toFixed(2)} 0`)
  .join('');

/** From here on a canvas line is a row of round dots: dashes with no length. */
export function dotted(ctx: CanvasRenderingContext2D, size: number, gap: number): void {
  ctx.lineCap = 'round';
  ctx.lineWidth = size;
  ctx.setLineDash([0, gap]);
}
