// A figure's words, placed so none sits on another. Labels used to be written
// wherever their shape put them: a side's name landed on the axis numbers, a
// point's letter on a label ("A" on "run = 1"), and two labels of one side
// merged ("hyphypnuse"). Now every word is collected first, the more important
// placed first, the rest moved to a free spot nearby (an axis number is dropped
// instead). Lines count too, less than words: a letter on a line is hard to
// read, a letter on a letter can't be read at all.
import type { XY } from './figureLayout';
import { width } from './print/lines';
import type { Tone } from './print/press';

export type Box = { x0: number; y0: number; x1: number; y1: number };

export type Word = {
  readonly group: number;
  readonly spots: readonly XY[];
  readonly text: string;
  readonly size: number;
  readonly tone: Tone;
  /** Placed in rank order, highest first. */
  readonly rank: number;
  /** Dropped rather than printed over other words (an axis number). */
  readonly optional?: boolean;
  /** A chemical formula: digits drawn as subscripts. */
  readonly chem?: boolean;
};

/** The box of a centred line of text, with a little air. */
function boxAt([x, y]: XY, text: string, size: number): Box {
  const [w, h] = [width(text, size, 620) + 6, size * 1.2];
  return { x0: x - w / 2, y0: y - h / 2, x1: x + w / 2, y1: y + h / 2 };
}

const overlap = (a: Box, b: Box) =>
  Math.max(0, Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0)) * Math.max(0, Math.min(a.y1, b.y1) - Math.max(a.y0, b.y0));

/** Spots around `at`, nearest first: for a point's name or a free label. */
export function around([x, y]: XY, r: number): XY[] {
  return [r, r * 1.6].flatMap((ring) =>
    Array.from({ length: 8 }, (_, i): XY => [x + Math.cos((i * Math.PI) / 4) * ring, y - Math.sin((i * Math.PI) / 4) * ring]),
  );
}

/** Small boxes every few pixels along a stroke from `a` to `b`. */
export function strokeBoxes(a: XY, b: XY, half = 4): Box[] {
  const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 6));
  return Array.from({ length: n + 1 }, (_, i) => {
    const [x, y] = [a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n];
    return { x0: x - half, y0: y - half, x1: x + half, y1: y + half };
  });
}

/** Every word with the spot it got. `spots` say where it wants to go, then
 * where it may go instead. `lines`: small boxes along the drawn strokes, to
 * keep words off them. `marks`: what is drawn over the words (a point's dot),
 * kept off them as firmly as another word: a dot on a "t" hides it. */
export function placeWords(words: readonly Word[], lines: readonly Box[], marks: readonly Box[]): (Word & { at: XY })[] {
  const taken = [...marks];
  const out: (Word & { at: XY })[] = [];
  for (const word of [...words].sort((a, b) => b.rank - a.rank)) {
    const pick = (spots: readonly XY[]) => {
      let best: { at: XY; box: Box; cost: number; onText: number } | null = null;
      for (const at of spots) {
        const box = boxAt(at, word.text, word.size);
        const onText = taken.reduce((sum, b) => sum + overlap(box, b), 0);
        const cost = onText * 10 + lines.reduce((sum, b) => sum + overlap(box, b), 0);
        if (best === null || cost < best.cost) best = { at, box, cost, onText };
        if (cost === 0) break;
      }
      return best;
    };
    let best = pick(word.spots);
    if (best !== null && best.onText > 0 && !word.optional) {
      // Every spot it asked for has words on it ("tangent, slope 2" on the
      // axis's "2"): slide those spots a line at a time, up and down.
      const h = word.size * 1.2;
      const slid = pick(word.spots.flatMap(([x, y]) => [1, 2, 3].flatMap((i): XY[] => [[x, y - i * h], [x, y + i * h]])));
      if (slid !== null && slid.cost < best.cost) best = slid;
    }
    if (best === null || (best.onText > 0 && word.optional)) continue;
    taken.push(best.box);
    out.push({ ...word, at: best.at });
  }
  return out;
}
