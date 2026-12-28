// Where the media card goes. In the middle while it is the answer; against the
// right edge while a map or diagram has the stage, or once the talk moves on.
// Never over the captions and call buttons, and beside open panels when there
// is room for both.

export interface Placed {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  /** Width over height of its picture: wider than the picture itself when a tall
   * one has less room than the narrowest card needs. */
  readonly ratio: number;
}

/** The bar under the picture: its name, earlier ones, and the buttons. */
export const BAR_HEIGHT = 52;
export const MIN_WIDTH = 280;
const EDGE = 24;
/** Below the top bar's buttons. */
const TOP = 72;
/** As high as a card at the side can stand. */
const UNDER_TOP = 58;
/** The captions (three lines at most) and the call buttons. */
const BOTTOM = 240;
const CENTRE_MAX = 760;
const SIDE_MAX = 400;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

/** A banner or a screenshot of a phone is shown whole inside a sane frame. */
export const frameRatio = (ratio: number): number => clamp(ratio, 0.62, 2.4);

export function placeMedia(
  view: { readonly width: number; readonly height: number },
  ratio: number,
  centred: boolean,
  /** The right edge of the panels open on the left (0 = none). */
  panels = 0,
  /** Where Regent's words begin, when they stand under the card at the side. */
  floor?: number,
): Placed {
  const beside = view.width - panels - 2 * EDGE >= MIN_WIDTH + 120 ? panels : 0;
  const room = view.width - beside - 2 * EDGE;
  const tallest = Math.max(140, view.height - TOP - BOTTOM - BAR_HEIGHT);
  const widest = Math.min(room, centred ? CENTRE_MAX : Math.min(SIDE_MAX, view.width * 0.32));
  if (!centred && floor !== undefined) {
    // As large as the room over his words is, and always within it.
    const high = Math.max(80, floor - UNDER_TOP - BAR_HEIGHT - 14);
    const width = Math.round(Math.max(MIN_WIDTH, Math.min(widest, high * ratio)));
    return { x: view.width - EDGE - width, y: UNDER_TOP, width, ratio: Math.max(ratio, width / high) };
  }
  const width = Math.round(Math.max(MIN_WIDTH, Math.min(widest, tallest * ratio)));
  const shape = Math.max(ratio, width / tallest);
  if (!centred) return { x: view.width - EDGE - width, y: TOP + 16, width, ratio: shape };
  const height = width / shape + BAR_HEIGHT;
  return {
    x: Math.round(Math.max(beside + EDGE, (view.width - width) / 2)),
    y: Math.round(TOP + Math.max(0, (view.height - TOP - BOTTOM - height) / 2)),
    width,
    ratio: shape,
  };
}
