// How open Regent's mouth is while he says a line: the letter shapes it, and
// the sound of his voice opens it, so he closes it in a pause.

/** He takes about this long for a letter, in ms. */
export const LETTER = 67;

/** 1 is his own smile as drawn, 0 is closed. */
const SHAPES: readonly (readonly [RegExp, number])[] = [
  [/a/i, 1.3],
  [/o/i, 1.15],
  [/e/i, 1],
  [/[iyuw]/i, 0.8],
  [/[mbpfv]/i, 0],
  [/[.,!? ]/i, 0.15],
];
/** Any other letter, and sounds without words. */
const HALF = 0.45;

const shape = (letter = ' ') => SHAPES.find(([which]) => which.test(letter))?.[1] ?? HALF;

/** The mouth for the letter at `at`. A vowel rings on into the letter after it,
 * unless the lips must close. Past the end of the words only the voice counts. */
export function lips(words: string, at: number): number {
  if (at >= words.length) return HALF * 1.6;
  const now = shape(words[at]);
  return now < 0.2 || at < 1 ? now : Math.max(now, shape(words[at - 1]) * 0.7);
}

/** How loud a voice is, 0 to 1, from what an AnalyserNode hears in each pitch. */
export function loudness(bins: Uint8Array): number {
  let sum = 0;
  for (let i = 1; i < 22; i++) sum += bins[i] ?? 0;
  return Math.min(1, sum / 21 / 150);
}
