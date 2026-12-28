// Regent's own cursor at work: what the shell says it is doing, and the few
// numbers its movement needs. The user's mouse is only borrowed for the click
// itself (regent-tools' computer_use/input.rs), so this is what they watch.
import type { Pt } from './flight';

/** From picking a thing up to letting go (plan.rs: `DRAG_STEPS` x `DRAG_GAP`,
 * as long as Windows' timers make it). */
export const DRAG_MS = 170;
/** How long the cursor stays where it last did something (long enough for the
 * next step of the same task to start from there), then its fade. */
export const STAY_MS = 6000;
export const FADE_MS = 240;

/** One action (src-tauri/src/hand.rs `Shown`), in this window's logical pixels. */
export interface HandAct {
  /** `point` presses nothing: it shows where something is. */
  readonly act: 'click' | 'double' | 'right' | 'scroll' | 'drag' | 'type' | 'key' | 'point';
  /** Where; null for the keyboard, which has no place of its own. */
  readonly at: readonly [number, number] | null;
  /** A drag's end, or the way a scroll goes (down and right are positive). */
  readonly to: readonly [number, number];
  /** Just beside `at`: where a cursor that is not on screen yet comes in from. */
  readonly from: readonly [number, number];
  /** The overlay went to another monitor: its old places mean nothing here. */
  readonly moved: boolean;
  readonly sent_ms: number;
  /** The click comes this long after that (`flight` in regent-tools'
   * computer_use/hand.rs): the cursor has to be there by then. */
  readonly fly_ms: number;
}

/** Ms left to get there on time, whatever the message took to arrive. */
export function flightMs({ sent_ms, fly_ms }: Pick<HandAct, 'sent_ms' | 'fly_ms'>, nowMs: number): number {
  return Math.min(Math.max(fly_ms - Math.max(nowMs - sent_ms, 0), 60), fly_ms);
}

/** A line from `from` to `to`: how long, and its angle in degrees. */
export function stretch(from: Pt, to: Pt): { length: number; angle: number } {
  const [dx, dy] = [to.x - from.x, to.y - from.y];
  return { length: Math.hypot(dx, dy), angle: (Math.atan2(dy, dx) * 180) / Math.PI };
}
