// What a search over the chats finds: by name first, then by what was said.
import { type SessionRow, byRecency, chatMatches } from '@/features/shell/domain/sessionList';

/** A piece of what was said; `hit` is what was searched for. */
export interface Part {
  readonly text: string;
  readonly hit: boolean;
}

/** The engine marks what it found: `the >>>trains<<< to Kyoto`. */
export function partsOf(snippet: string): readonly Part[] {
  return snippet
    .split(/(>>>[\s\S]*?<<<)/)
    .filter((text) => text !== '')
    .map((text) => (text.startsWith('>>>') ? { text: text.slice(3, -3), hit: true } : { text, hit: false }));
}

/** What to look for in the opened chat: what was typed when it stands there
 * like that, else the first word that was found. */
export function wordsToFind(query: string, snippet: string): string {
  const said = partsOf(snippet);
  const typed = query.trim();
  const plain = said.map((p) => p.text).join('');
  return plain.toLowerCase().includes(typed.toLowerCase()) ? typed : (said.find((p) => p.hit)?.text ?? typed);
}

export interface FoundChat {
  readonly session: SessionRow;
  readonly snippet?: string;
  readonly said?: readonly Part[];
}

/** `hits`: the engine's best message for each chat, best chat first. */
export function foundChats(
  sessions: readonly SessionRow[],
  query: string,
  hits: ReadonlyMap<string, string>,
  fallback: string,
  most: number,
): readonly FoundChat[] {
  const named = sessions.filter((s) => chatMatches(s, query, fallback)).sort(byRecency);
  const known = new Map(sessions.map((s) => [s.id, s]));
  const said = [...hits].flatMap(([id, snippet]): FoundChat[] => {
    const session = known.get(id);
    return session === undefined || named.includes(session) ? [] : [{ session, snippet, said: partsOf(snippet) }];
  });
  // Half the room is kept for each when both have plenty.
  const names = named.slice(0, Math.max(most - said.length, Math.ceil(most / 2)));
  return [...names.map((session) => ({ session })), ...said].slice(0, most);
}
