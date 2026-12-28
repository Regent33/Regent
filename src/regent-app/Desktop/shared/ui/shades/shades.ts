// Regent's pixel glass. The shades (the avatar's sunglasses, on the Regent
// anywhere pill, the chat box and the startup screen) and the agents'
// characters (characters.ts) are drawn the same way, as ONE glass object
// each (GlassPixels): a body, light on the edges that face up, a faint
// reflection on the edges that face down, and glare where the art asks for
// it. Pure: lists of horizontal runs to draw.

/** `#` frame and lenses, `=` the bridge; both are the body. */
export const SHADES = [
  '#........................#',
  '###########....###########',
  '.##########====##########.',
  '.##########....##########.',
  '.##########....##########.',
  '.##########....##########.',
  '..#########....#########..',
  '...#######......#######...',
] as const;

export const SHADES_W = SHADES[0].length;
export const SHADES_H = SHADES.length;

/** Pixel art: rows of equal length; `.` is empty, anything else is glass. */
export type Grid = readonly string[];

/** `[x, y, width]` in grid cells: one rect per run instead of one per cell. */
export type Run = readonly [x: number, y: number, w: number];

export interface GlassParts {
  readonly body: readonly Run[];
  readonly top: readonly Run[];
  readonly bottom: readonly Run[];
  readonly glare: readonly Run[];
}

/** The avatar's glare: a "/" two cells thick, rising across each lens. */
const glareAt = (x: number, y: number) =>
  [0, 15].some((lens) => {
    const i = 6 - y;
    return i >= 0 && i < 5 && (x === 3 + i + lens || x === 4 + i + lens);
  });

function runs(grid: Grid, keep: (x: number, y: number) => boolean): Run[] {
  const out: Run[] = [];
  const width = grid[0]?.length ?? 0;
  for (let y = 0; y < grid.length; y++) {
    for (let x = 0; x < width; x++) {
      if (!keep(x, y)) continue;
      let w = 1;
      while (x + w < width && keep(x + w, y)) w++;
      out.push([x, y, w]);
      x += w;
    }
  }
  return out;
}

/** Any grid as glass: its body, lit top edges, shaded bottom edges, and the
 * cells `glare` picks. */
export function glassParts(grid: Grid, glare: (x: number, y: number) => boolean = () => false): GlassParts {
  const inked = (x: number, y: number) => (grid[y]?.[x] ?? '.') !== '.';
  return {
    body: runs(grid, inked),
    top: runs(grid, (x, y) => inked(x, y) && !inked(x, y - 1)),
    bottom: runs(grid, (x, y) => inked(x, y) && !inked(x, y + 1)),
    glare: runs(grid, (x, y) => inked(x, y) && glare(x, y)),
  };
}

export const shadesParts = (): GlassParts => glassParts(SHADES, glareAt);
