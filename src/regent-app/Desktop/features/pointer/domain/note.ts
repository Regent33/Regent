// The words Regent writes on the owner's screen beside what it points at.
// They stay up together, numbered when there are several, until the next
// answer. Pure: which ones are up, and where each card goes.
import { isMark, type MarkSpot, markPath } from './mark';
import { around, cursorAt, type Spot } from './spot';

export interface Noted extends MarkSpot {
  readonly mark: string;
  readonly label: string;
  readonly lines: readonly (readonly number[])[];
  /** What is written beside it; empty for a plain pointer. */
  readonly note: string;
  /** The first thing this answer points at: the last answer's notes go. */
  readonly first: boolean;
}

/** The notes up once `shot` arrives. */
export function keep<S extends Noted>(up: readonly S[], shot: S): readonly S[] {
  const left = shot.first ? [] : up;
  return shot.note ? [...left, shot] : left;
}

const MAX_WIDTH = 260;
/** The card's padding, its number and the space after it. */
const CHROME = 52;
const LINE = 20;
/** Clear of the mark round the thing. */
const GAP = 20;
const EDGE = 8;

/** ponytail: the size is reckoned from the letters (the card is drawn at this
 * width), so an odd font can wrap a line late; measure it if that ever shows. */
function cardSize(note: string): { width: number; height: number } {
  const letters = [...note].reduce((sum, c) => sum + (c > '\u2e80' ? 15 : 7.4), 0);
  const width = Math.min(letters + CHROME, MAX_WIDTH);
  return { width, height: 14 + LINE * Math.ceil(letters / (width - CHROME) - 0.001) };
}

/** What the note is about, its mark included. */
function about(s: Noted): Spot {
  if (s.line?.length === 4) {
    const [x1, y1, x2, y2] = s.line;
    return around([[x1, y1, 0, 0], [x2, y2, 0, 0]]);
  }
  if (s.lines.length) return around(s.lines);
  // A circle clears the corners of what is in it, so it reaches further out.
  const [w, h] = s.mark === 'circle' ? [s.w * Math.SQRT2, s.h * Math.SQRT2] : [s.w, s.h];
  return { x: s.x - w / 2, y: s.y - h / 2, width: w, height: h };
}

const overlap = (a: Spot, b: Spot) =>
  a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height;

/** Where each note's card goes: beside its thing, on the screen, clear of the
 * things and cards before it and of the cursor. In order, so one that is up
 * never moves when another joins it. */
export function layNotes(notes: readonly Noted[], screen: { width: number; height: number }): Spot[] {
  const taken: Spot[] = [];
  return notes.map((one) => {
    const thing = about(one);
    const { width, height } = cardSize(one.note);
    const cursor = around([cursorAt(isMark(one.mark) ? markPath(one.mark, one).tip : one, '')]);
    const [left, right] = [thing.x - GAP - width, thing.x + thing.width + GAP];
    const [above, below] = [thing.y - GAP - height, thing.y + thing.height + GAP];
    const [middleX, middleY] = [thing.x + (thing.width - width) / 2, thing.y + (thing.height - height) / 2];
    const fit = (v: number, room: number, size: number) => Math.min(Math.max(v, EDGE), room - EDGE - size);
    // The cursor hangs below and to the right of the mark: over it, or past it.
    const places = [
      [right, middleY], [middleX, above], [middleX, below], [left, middleY],
      [right, cursor.y - height], [cursor.x + cursor.width, middleY],
      [right, above], [left, above], [left, below], [right, below],
    ];
    // Every row above and below too, when the near places are all taken.
    for (let step = 1; step <= 8; step++) {
      for (const y of [above - step * (height + EDGE), below + step * (height + EDGE)]) places.push([middleX, y]);
    }
    const cards = places.map(([x, y]) => ({ x: fit(x, screen.width, width), y: fit(y, screen.height, height), width, height }));
    const clear = (card: Spot, off: readonly Spot[]) => !off.some((other) => overlap(card, other));
    const card =
      cards.find((c) => clear(c, [thing, cursor, ...taken])) ?? cards.find((c) => clear(c, [thing])) ?? cards[0];
    taken.push(thing, card);
    return card;
  });
}
