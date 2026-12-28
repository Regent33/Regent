// Finding words in the open chat (Ctrl+F), over the text on screen: one piece
// per text node. Pure, so the rules are tested without a browser.

export interface TextPiece {
  readonly text: string;
  /** The paragraph, list item, cell or code block it is in. */
  readonly block: unknown;
}

export interface TextPoint {
  readonly piece: number;
  readonly offset: number;
}

export interface TextMatch {
  readonly from: TextPoint;
  readonly to: TextPoint;
}

/** Between blocks: a character nobody can type, so no match crosses it. */
const GAP = '\u0000';

/** Every match of `query`, in reading order. A match may cross text nodes (bold,
 * links, colored code) but not blocks. */
export function findMatches(pieces: readonly TextPiece[], query: string): TextMatch[] {
  const words = query.trim();
  if (words === '') return [];
  // The page shows a line break inside a paragraph as a space.
  const pattern = new RegExp(words.replace(/[\\^$.*+?()[\]{}|/]/g, '\\$&').replace(/\s+/g, '\\s+'), 'giu');

  let text = '';
  const starts: number[] = [];
  pieces.forEach((piece, i) => {
    if (i > 0 && piece.block !== pieces[i - 1].block) text += GAP;
    starts.push(text.length);
    text += piece.text;
  });

  let piece = 0;
  /** `at` only grows, so one walk over the pieces serves every match. */
  const point = (at: number): TextPoint => {
    while (piece + 1 < starts.length && starts[piece] + pieces[piece].text.length < at) piece += 1;
    return { piece, offset: at - starts[piece] };
  };
  return Array.from(text.matchAll(pattern), (m) => {
    const from = point(m.index + 1); // the piece holding the first letter
    return {
      from: { piece: from.piece, offset: from.offset - 1 },
      to: point(m.index + m[0].length),
    };
  });
}

/** The match `step` away, going round at both ends; -1 when there is none. */
export function nextMatch(current: number, count: number, step: 1 | -1): number {
  return count === 0 ? -1 : (current + step + count) % count;
}

/** Where a new search lands: the first match on screen or below it, else the
 * closest above. `bottom` measures a match's lower edge from the top of the
 * view; matches run down the page, so halving asks about a handful of them. */
export function startAt(count: number, bottom: (match: number) => number): number {
  let low = 0;
  let high = count;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (bottom(middle) > 0) high = middle;
    else low = middle + 1;
  }
  return Math.min(low, count - 1);
}
