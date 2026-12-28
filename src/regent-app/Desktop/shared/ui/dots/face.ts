// A face in dots, with a mouth that opens and closes.
import { PAPER_RADIUS, type Picture, type Words } from './grid';
import { COLS, dotSizes, PORTRAITS, ROWS, type Who } from './portrait';

/** A look over the edge: down to just under his glasses or her eyes, and the
 * hair, not the shoulders, on the middle. Cut through the glasses, an ear was
 * left as a lump. */
const PEEK = { rows: { him: 47, her: 50 }, aside: 6 };

/** Him or her, on the page's `middle`, standing on its bottom edge, or with
 * `peeks` behind it, looking over. */
export function portrait(base: Omit<Picture, 'lens' | 'eyes'>, peeks = false, middle = base.grid.width / 2, who: Who = 'him'): Picture {
  const { grid, radii, ink } = base;
  const { cols, rows, pitch } = grid;
  const { lenses, eyes, mouth: at } = PORTRAITS[who];
  const drawing = dotSizes(PORTRAITS[who], ink);
  const size = (i: number, j: number) => (drawing(i, j) / 15) * pitch * 0.5625;
  const lens = new Uint8Array(cols * rows);
  const drawn = new Set<number>();
  const x0 = Math.round((middle - grid.left) / pitch - COLS / 2) + (peeks ? PEEK.aside : 2);
  const y0 = rows - (peeks ? PEEK.rows[who] : ROWS);
  const put = (i: number, j: number, set: (n: number) => void) => {
    if (i + x0 >= 0 && i + x0 < cols && j + y0 >= 0 && j + y0 < rows) set((j + y0) * cols + i + x0);
  };
  for (let j = 0; j < ROWS; j++) {
    let first = -1;
    let last = -1;
    for (let i = 0; i < COLS; i++) {
      if (drawing(i, j) === 0) continue;
      if (first < 0) first = i;
      last = i;
      put(i, j, (n) => ((radii[n] = size(i, j)), drawn.add(n)));
    }
    // No paper dots inside the face: a parting in the hair is a parting.
    for (let i = first; i >= 0 && i <= last; i++) put(i, j, (n) => radii[n]! <= PAPER_RADIUS && !drawn.has(n) && (radii[n] = 0));
  }
  for (const [eye, row, from, to] of lenses) for (let i = from!; i <= to!; i++) put(i, row!, (n) => (lens[n] = eye!));
  const cells: number[] = [];
  const spots: [number, number][] = [];
  for (let j = at.rows[0]; j < at.rows[1]; j++) for (let i = 0; i < at.lips.length; i++) put(i + at.column, j, (n) => (cells.push(n), spots.push([i, j])));
  const mouth = { cells, sizes: (open: number) => spots.map(([i, j]) => lip((row) => size(i + at.column, row), at.lips[i]!, j, open)) };
  const eye = (k: 0 | 1) => [grid.left + (eyes[k][0] + x0 + 0.5) * pitch, grid.top + (eyes[k][1] + y0 + 0.5) * pitch] as const;
  return { ...base, lens, mouth, eyes: [eye(0), eye(1)] };
}

/** One dot of a column of the mouth when it is `open`; `size` is the drawing's,
 * by row. The upper lip and the teeth stay where they are drawn, the lower lip
 * moves, and what lies between is drawn closer together or further apart.
 * Every line stays one dot thick. */
function lip(size: (row: number) => number, [up, low]: readonly [number, number], j: number, open: number): number {
  if (j <= up) return size(j);
  const now = up + 1 + (low - up - 1) * open;
  const row = j < now - 1 ? up + ((j - up) * (low - 1 - up)) / (now - 1 - up) : Math.min(low + 1, low + j - now); // under the lip there is only cheek
  const [from, part] = [Math.floor(row), row - Math.floor(row)];
  return size(from) * (1 - part) + size(from + 1) * part;
}

/** Each dot of a picture, those of a moving mouth too, times `much` at its place. */
function scale(picture: Picture, much: (x: number, y: number) => number): Picture {
  const { grid, radii, mouth } = picture;
  const { cols, pitch } = grid;
  const at = (n: number) => much(grid.left + ((n % cols) + 0.5) * pitch, grid.top + (Math.floor(n / cols) + 0.5) * pitch);
  for (let n = 0; n < radii.length; n++) if (radii[n]! > 0) radii[n]! *= at(n);
  if (mouth === undefined) return picture;
  const left = mouth.cells.map(at);
  return { ...picture, mouth: { cells: mouth.cells, sizes: (open) => mouth.sizes(open).map((size, k) => size * left[k]!) } };
}

/** Takes the dots away under a box of words with round corners. */
export function clear(picture: Picture, [l, t, r, b]: Words): Picture {
  return scale(picture, (x, y) => (Math.hypot(Math.max(l + 14 - x, 0, x - r + 14), Math.max(t + 14 - y, 0, y - b + 14)) < 14 ? 0 : 1));
}

/** The dots get smaller and smaller toward a box of words. Above and below it
 * that takes longer, so hair beside it stays hair. */
export function fade(picture: Picture, [l, t, r, b]: Words): Picture {
  return scale(picture, (x, y) => {
    const k = Math.min(1, Math.hypot(3.2 * Math.max(l - x, 0, x - r), Math.max(t - y, 0, y - b)) / 58);
    return k * k * (3 - 2 * k);
  });
}
