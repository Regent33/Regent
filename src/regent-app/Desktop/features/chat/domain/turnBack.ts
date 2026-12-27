// Which saved message stands behind a bubble. Edit and Try again cut the chat
// there, so they must name that one and no other.
import { splitPromptDecorations } from '@/shared/kernel/promptDecorations';
import type { TranscriptItem } from '@/shared/kernel/transcript';

export interface StoredRow {
  readonly id?: number;
  readonly role?: string;
  readonly text?: string;
}

/** Your messages that reached the engine. */
const sent = (items: readonly TranscriptItem[]): string[] =>
  items.flatMap((i) => (i.kind === 'user' && !i.unsent ? [i.text.trim()] : []));
const count = (all: readonly string[], one: string): number => all.filter((words) => words === one).length;

/** The saved row of the user message at `at`; none when it was never saved.
 * The same words may have been sent twice, so they are counted from the end. */
export function storedId(rows: readonly StoredRow[], items: readonly TranscriptItem[], at: number): number | undefined {
  const item = items[at];
  if (item?.kind !== 'user' || item.unsent) return undefined;
  const words = item.text.trim();
  const later = sent(items.slice(at + 1));
  const asked = rows.filter((r) => r.role === 'user').map((r) => ({ id: r.id, words: splitPromptDecorations(r.text ?? '').text }));
  const found = asked.flatMap((r, i) => (r.words === words ? [i] : [])).at(-1 - count(later, words));
  if (found === undefined) return undefined;
  // Everything from this row on goes for good. If a message the screen keeps
  // would go too, this is an older one with the same words.
  const goes = asked.slice(found).map((r) => r.words);
  const tooFar = sent(items.slice(0, at)).some((kept) => count(goes, kept) > count([words, ...later], kept));
  return tooFar ? undefined : asked[found].id;
}

const ATTACHED = /^\[attached (?:file|folder): (.+)\]$/gm;

/** The files a saved message carried: they are still on disk. */
export const attachedPaths = (stored: string): string[] => [...stored.matchAll(ATTACHED)].map((m) => m[1].trim());

/** The user message that began the turn the item at `at` belongs to. */
export const askedAt = (items: readonly TranscriptItem[], at: number): number =>
  items.findLastIndex((i, k) => k <= at && i.kind === 'user');
