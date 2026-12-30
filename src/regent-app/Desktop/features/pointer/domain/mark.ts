// A mark on the owner's real screen around what Regent pointed at: a circle,
// box or underline drawn like a pen would, or a stroke traced along a line
// (a triangle's side), in the overlay's logical pixels. Pure: the path and
// where the arrow lands beside it.
type Pt = { readonly x: number; readonly y: number };

export type MarkKind = 'circle' | 'box' | 'underline' | 'trace';

/** Where the thing is: its centre and size, for a line its two ends, and for
 * text over several lines each one's `[left, top, width, height]`. */
export interface MarkSpot {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly line?: readonly number[] | null;
  readonly lines?: readonly (readonly number[])[];
}

/** Room between the thing and the mark. */
const PAD = 10;
/** An underline sits closer: any lower and it strikes out the next line. */
const UNDER = 5;
/** A thing whose size is unknown (vision gave a point only) still gets a mark. */
const FALLBACK = 64;
/** The circle closes past where it started, the way a pen loop does. */
const OVERSHOOT = 0.12;
const STEPS = 48;

export function isMark(kind: string | undefined): kind is MarkKind {
  return kind === 'circle' || kind === 'box' || kind === 'underline' || kind === 'trace';
}

/** Along a line, a little past each end; the arrow lands just beyond its end. */
function trace([x1, y1, x2, y2]: readonly number[], fmt: (v: number) => number): { d: string; tip: Pt } {
  const len = Math.hypot(x2 - x1, y2 - y1) || 1;
  const [ux, uy] = [(x2 - x1) / len, (y2 - y1) / len];
  const [ax, ay, bx, by] = [x1 - ux * 6, y1 - uy * 6, x2 + ux * 6, y2 + uy * 6];
  // A pen's gentle bow, a few pixels off the straight line.
  const [cx, cy] = [(ax + bx) / 2 - uy * 4, (ay + by) / 2 + ux * 4];
  const d = `M${fmt(ax)} ${fmt(ay)}Q${fmt(cx)} ${fmt(cy)} ${fmt(bx)} ${fmt(by)}`;
  return { d, tip: { x: x2 + ux * 18, y: y2 + uy * 18 } };
}

const n = (v: number) => Math.round(v * 10) / 10;

/** A stroke under each line of the words; the arrow lands past the last one. */
function underline(rows: readonly (readonly number[])[]): { d: string; tip: Pt } {
  const strokes = rows.map(([left, top, width, height]) => {
    const [l, r, y] = [left - 3, left + width + 3, top + height + UNDER];
    return { d: `M${n(l)} ${n(y)}Q${n((l + r) / 2)} ${n(y + 3)} ${n(r)} ${n(y - 1)}`, tip: { x: r + 6, y: y + 4 } };
  });
  return { d: strokes.map((s) => s.d).join(''), tip: strokes[strokes.length - 1].tip };
}

/** The mark's SVG path around a `w`×`h` thing centred on `x`,`y`, and the
 * spot just outside it where the arrow lands (so it never covers the thing). */
export function markPath(kind: MarkKind, { x, y, w, h, line, lines }: MarkSpot): { d: string; tip: Pt } {
  if (kind === 'trace' && line?.length === 4) return trace(line, n);
  if (kind === 'underline') return underline(lines?.length ? lines : [[x - (w || FALLBACK) / 2, y - (h || FALLBACK) / 2, w || FALLBACK, h || FALLBACK]]);
  const hw = (w > 0 ? w : FALLBACK) / 2 + PAD;
  const hh = (h > 0 ? h : FALLBACK) / 2 + PAD;
  if (kind === 'box') {
    const [l, t, r, b] = [x - hw, y - hh, x + hw, y + hh];
    return { d: `M${n(l)} ${n(t)}H${n(r)}V${n(b)}H${n(l)}V${n(t - 6)}`, tip: { x: r, y: b } };
  }
  // An ellipse from the top-left, a little past a full turn, slightly wider
  // at the end than the start: one hand-drawn loop. √2 so it clears the
  // thing's corners, not just its sides.
  const [rx, ry] = [(hw - PAD) * Math.SQRT2 + PAD, (hh - PAD) * Math.SQRT2 + PAD];
  const start = -0.6 * Math.PI;
  const pts = Array.from({ length: STEPS + 1 }, (_, i) => {
    const t = i / STEPS;
    const a = start + t * 2 * Math.PI * (1 + OVERSHOOT);
    const grow = 1 + 0.06 * t;
    return `${n(x + Math.cos(a) * rx * grow)} ${n(y + Math.sin(a) * ry * grow)}`;
  });
  const lowerRight = Math.PI / 4;
  return {
    d: `M${pts.join('L')}`,
    tip: { x: x + Math.cos(lowerRight) * rx, y: y + Math.sin(lowerRight) * ry },
  };
}
