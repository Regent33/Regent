// Butler Point's flight: a quadratic arc from the cursor to the target.
export interface Pt {
  readonly x: number;
  readonly y: number;
}

export interface Flight {
  readonly control: Pt;
  readonly durationMs: number;
}

const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);

/** Settings → Safety → Pointer speed: how much longer or shorter a flight is. */
const PACE: Record<string, number> = { slow: 2, fast: 0.5 };

/** Bows the arc upward by a share of the distance; longer hops fly longer,
 * 350–900 ms at the normal speed. */
export function planFlight(from: Pt, to: Pt, speed = ''): Flight {
  const distance = Math.hypot(to.x - from.x, to.y - from.y);
  const lift = clamp(distance * 0.25, 24, 180);
  return {
    control: { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 - lift },
    durationMs: Math.round(clamp(distance * 0.6, 350, 900) * (PACE[speed] ?? 1)),
  };
}

/** How long the arrow stays: while Butler talks about it, never too briefly
 * to notice, never stuck on screen. */
export const DWELL = { minMs: 3000, lingerMs: 2000, maxMs: 20_000 } as const;
/** Written notes are there to be followed, so they outlast the voice. */
export const NOTE_DWELL = { minMs: 3000, lingerMs: 20_000, maxMs: 60_000 } as const;

/** Ms from now until the arrow fades, once Butler has finished speaking.
 * `nowMs` and `flightMs` are measured from when the shot arrived. */
export function fadeAfterRelease(nowMs: number, flightMs: number, dwell: typeof DWELL | typeof NOTE_DWELL = DWELL): number {
  const wanted = Math.max(nowMs, flightMs + dwell.minMs) + dwell.lingerMs;
  return Math.max(Math.min(wanted, flightMs + dwell.maxMs) - nowMs, 0);
}

export function pointOnArc(from: Pt, control: Pt, to: Pt, t: number): Pt {
  const u = 1 - t;
  return {
    x: u * u * from.x + 2 * u * t * control.x + t * t * to.x,
    y: u * u * from.y + 2 * u * t * control.y + t * t * to.y,
  };
}
