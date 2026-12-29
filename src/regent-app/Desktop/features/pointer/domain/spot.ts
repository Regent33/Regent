// The part of the screen Regent is showing or using right now, its own cursor
// included, so that its pill keeps off it. Pure.
import type { Pt } from './flight';
import { isMark, type MarkSpot, markPath } from './mark';

export interface Spot {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

type Box = readonly number[];

/** One rectangle round `[left, top, width, height]` boxes. */
export function around(boxes: readonly Box[]): Spot {
  const x = Math.min(...boxes.map(([left]) => left));
  const y = Math.min(...boxes.map(([, top]) => top));
  const right = Math.max(...boxes.map(([left, , width]) => left + width));
  const bottom = Math.max(...boxes.map(([, top, , height]) => top + height));
  return { x, y, width: right - x, height: bottom - y };
}

/** Regent's cursor and the tag that hangs below and to the right of its tip.
 * ponytail: the width is a guess from the letters, and a tag that flips left at
 * the screen's edge is not counted; measure the element if that ever shows. */
export const cursorAt = ({ x, y }: Pt, tag = 'Regent'): Box => [x, y, 32 + Math.min(24 + tag.length * 7.5, 240), 64];

/** What a pointing shot covers: the thing, or every line of the words, and the
 * cursor that has landed beside it. */
export function shown(s: MarkSpot & { mark: string; label: string; lines: readonly Box[] }): Spot {
  const things = s.lines.length ? s.lines : [[s.x - s.w / 2, s.y - s.h / 2, s.w, s.h]];
  return around([...things, cursorAt(isMark(s.mark) ? markPath(s.mark, s).tip : s, s.label)]);
}
