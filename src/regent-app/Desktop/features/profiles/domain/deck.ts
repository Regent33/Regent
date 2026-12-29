/** What was typed as a profile's name, in the letters the engine takes. */
export const asName = (typed: string): string =>
  typed
    .trim()
    .toLowerCase()
    .normalize('NFD')
    .replace(/([a-z])\p{M}+/gu, '$1') // é is e, but й stays й and が stays が
    .normalize('NFC')
    .replace(/[\s_]+/g, '-');

/** What the last card of the deck covers, in columns and rows, so no hole is
 * left. The first card stands alone at the left, two rows high; `cards` more
 * follow, two to its right and then three to a row. */
export function lastCard(cards: number): readonly [columns: number, rows: number] {
  if (cards < 3) return [3 - cards, 2];
  if (cards < 5) return [5 - cards, 1];
  return [3 - ((cards - 5) % 3), 1];
}
