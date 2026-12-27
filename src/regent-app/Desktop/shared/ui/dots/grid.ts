// The grid every dot stands on, and what a picture made of dots is.
import { ROWS, type Who } from './portrait';

export interface Grid {
  readonly width: number;
  readonly height: number;
  readonly dpr: number;
  readonly pitch: number;
  readonly cols: number;
  readonly rows: number;
  readonly left: number;
  readonly top: number;
}

export interface Picture {
  readonly grid: Grid;
  readonly radii: Float32Array;
  readonly lens?: Uint8Array;
  readonly eyes?: readonly [readonly [number, number], readonly [number, number]];
  /** The cells around the mouth, and their sizes for a mouth that is more or less open. */
  readonly mouth?: { readonly cells: readonly number[]; sizes(open: number): readonly number[] };
  /** Dark dots on a white page. */
  readonly ink: boolean;
  readonly color: readonly [number, number, number];
}

/** Paper dots stand about this far apart. */
const PAPER_GAP = 25;
export const PAPER_RADIUS = 0.85;
/** The same, in cells of the grid. */
export const paperStep = (grid: Grid) => Math.round(PAPER_GAP / grid.pitch);

/** An odd number of columns, so one runs down the middle of the page. The cells
 * grow a little with the window, so the face fits a small one and fills a big one. */
export function gridFor(width: number, height: number, dpr: number): Grid {
  const pitch = Math.min(9, Math.max(3.6, (height * 0.84) / ROWS));
  const [cols, rows] = [Math.ceil(width / pitch) | 1, Math.ceil(height / pitch)];
  return { width, height, dpr, pitch, cols, rows, left: (width - cols * pitch) / 2, top: height - rows * pitch };
}

/** A box of words: the paper leaves its dots out there. */
export type Words = readonly [left: number, top: number, right: number, bottom: number];

/** What stands on the page and must stay readable. */
export interface Page {
  /** Where the middle of a conversation, or of a face, is; the page's own when left out. */
  readonly middle?: number;
  readonly words?: readonly Words[];
  /** What is said or shown on a call: paper and face fade out toward it from far away. */
  readonly said?: readonly Words[];
  /** Where the hair begins, for a look over the bottom edge. */
  readonly faceTop?: number;
  /** Whose face it is; his when left out. */
  readonly who?: Who;
}
