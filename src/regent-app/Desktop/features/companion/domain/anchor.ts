// Where Regent anywhere's widget stack sits: below and to the right of the
// pointer, sliding along the screen's edge until all of it shows. "The bigger
// half" put the card over the very formula it explained (live test
// 2026-10-18): the thing asked about is usually just above-left of where the
// pointer rests. Always the top-left corner, in the overlay's pixels: an
// answer grows as it types, and pinned by any other corner the words already
// there would move. Pure.
type Pt = { readonly x: number; readonly y: number };
type Size = { readonly width: number; readonly height: number };

const EDGE = 8;
/** Clear air between the widget and what Regent is showing. */
const AIR = 24;

/** The part of the overlay that takes clicks: the widget, or the whole screen
 * mid-drag (so a quick flick never drops it) and while its card fills it.
 * Nothing on show takes none, or the screen underneath would go dead. */
export function clickArea(stack: (Pt & Size) | null, whole: boolean, view: Size): (Pt & Size) | null {
  return stack && whole ? { x: 0, y: 0, ...view } : stack;
}

export function anchorBeside(at: Pt, view: Size, stack: Size, gap: number): { left: number; top: number } {
  const last = { x: view.width - stack.width - EDGE, y: view.height - stack.height - EDGE };
  const right = at.x + gap;
  const below = at.y + gap;
  // In the corner, sliding both ways would cover the pointer: go beside it.
  const left = right > last.x && below > last.y ? at.x - gap - stack.width : Math.min(right, last.x);
  return { left: Math.max(EDGE, left), top: Math.max(EDGE, Math.min(below, last.y)) };
}

/** `at`, unless the widget would cover `spot`, what Regent points at or uses:
 * then the shortest step that uncovers it. Stays if nowhere is clear. */
export function clearOf(at: { left: number; top: number }, stack: Size, spot: Pt & Size, view: Size): { left: number; top: number } {
  const [l, t] = [spot.x - AIR - stack.width, spot.y - AIR - stack.height];
  const [r, b] = [spot.x + spot.width + AIR, spot.y + spot.height + AIR];
  if (at.left <= l || at.left >= r || at.top <= t || at.top >= b) return at;
  const step = (p: typeof at) => Math.abs(p.left - at.left) + Math.abs(p.top - at.top);
  const [best] = [{ ...at, left: r }, { ...at, top: b }, { ...at, left: l }, { ...at, top: t }]
    .filter((p) => p.left >= EDGE && p.top >= EDGE && p.left + stack.width <= view.width - EDGE && p.top + stack.height <= view.height - EDGE)
    .sort((p, q) => step(p) - step(q));
  return best ?? at;
}
