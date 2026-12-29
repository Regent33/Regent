// When each word of an answer types itself in, and how the bubble grows
// around it. Words come a sentence at a time, as the voice starts on it, and
// type at about twice the speed of speech: never behind the voice, never a
// wall of text ahead of it. Times are milliseconds on one clock. Pure.

export interface Typed {
  readonly at: number;
  readonly ms: number;
}

const PER_LETTER = 26;
/** An answer with no voice arrives whole; it still types in within this. */
const LONGEST = 1_800;

/** `done` plus timings for the words after it, from `now` or once `done` ends. */
export function typeOut(words: readonly string[], done: readonly Typed[], now: number): readonly Typed[] {
  const fresh = words.slice(done.length);
  if (fresh.length === 0) return done;
  // A space takes a letter's time too.
  const letters = fresh.reduce((sum, word) => sum + word.length + 1, 0);
  const each = Math.min(PER_LETTER, LONGEST / letters);
  const last = done[done.length - 1];
  let at = Math.max(now, last ? last.at + last.ms : now);
  return [
    ...done,
    ...fresh.map((word) => {
      const typed = { at, ms: (word.length + 1) * each };
      at += typed.ms;
      return typed;
    }),
  ];
}

/** Where a word sits in the finished text. */
export interface Spot {
  readonly right: number;
  readonly bottom: number;
}

/** How the bubble grows. Two clocks, because the next line opens while the
 * last word on this one is still widening it. */
export interface Growth {
  readonly widths: readonly { readonly at: number; readonly width: number }[];
  /** `y` is how far earlier lines have moved up. */
  readonly heights: readonly { readonly at: number; readonly height: number; readonly y: number }[];
}

/** A new line opens just before its first letter; after a pause, with it. At
 * most half a word long, so two openings never overlap. */
const lineMs = (word: Typed) => Math.min(130, word.ms / 2);

/** The bubble hugs what has been typed: it widens with the caret, opens a line
 * at a time up to `tallest`, and then lets the oldest line go. */
export function growth(spots: readonly Spot[], typed: readonly Typed[], tallest: number): Growth {
  const widths: { at: number; width: number }[] = [];
  const heights: { at: number; height: number; y: number }[] = [];
  let width = 0;
  let bottom = 0;
  const open = (from: number, to: number, next: number) => {
    for (const [at, end] of [[from, bottom], [to, next]]) {
      const height = Math.min(tallest, end);
      heights.push({ at, height, y: end - height });
    }
    bottom = next;
  };
  spots.forEach((spot, i) => {
    const { at, ms } = typed[i];
    if (spot.bottom > bottom) {
      const before = typed[i - 1];
      if (before && at - before.at - before.ms < 1) open(at - lineMs(before), at, spot.bottom);
      else open(at, at + lineMs(typed[i]), spot.bottom);
    }
    widths.push({ at, width });
    width = Math.max(width, spot.right);
    widths.push({ at: at + ms, width });
  });
  return { widths, heights };
}
