// Which words of Regent's answer stand on the page. An answer grows sentence by
// sentence; when the next one has no room the page starts again with it, so the
// words you are reading never move.

export const wordsOf = (text: string): string[] => text.split(/\s+/).filter(Boolean);

/** How many words at the start are still the same. */
export function sameWords(before: readonly string[], now: readonly string[]): number {
  const end = before.findIndex((word, i) => word !== now[i]);
  return end < 0 ? before.length : end;
}

/** Is this another answer, and not the last one going on? The last word may
 * still have been growing. */
export const startsOver = (before: readonly string[], now: readonly string[]): boolean =>
  before.length === 0 || sameWords(before, now) < before.length - 1;

const ENDS = /[.!?…:]["'”’)\]]*$/;

/** The page starting at `from` is full: where the sentence with word `next` begins. */
export function nextPage(words: readonly string[], from: number, next: number): number {
  for (let i = Math.min(next, words.length - 1); i > from; i--) if (ENDS.test(words[i - 1]!)) return i;
  return from;
}
