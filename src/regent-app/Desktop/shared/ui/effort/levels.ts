// The slider's line runs Low, Medium, High, XHigh, Max, Ultra. Default is not on it: it
// means "the model's own setting", and has its own button above.
import type { Effort } from './effortStore';

export const LINE = ['low', 'medium', 'high', 'xhigh', 'max', 'ultra'] as const;
const FIRST = 1;
export const LAST = LINE.length;

/** A level's step, 1 to LAST. Default has none; it counts as Medium where a
 * number is needed. */
export const stepOf = (level: Effort): number => LINE.indexOf(level === 'default' ? 'medium' : level) + FIRST;

/** A level's place along the line, 0 to 1. */
export const placeOf = (level: Effort): number => (stepOf(level) - FIRST) / (LAST - FIRST);

/** The water and the beams grow up to Max, 0 to 1; Ultra adds its own to that. */
export const powerOf = (level: Effort): number => placeOf(level) / placeOf('max');

/** The level nearest to a place along the line. */
export const levelAt = (place: number): Effort =>
  LINE[Math.round(Math.min(1, Math.max(0, place)) * (LAST - FIRST))] ?? 'medium';
