// The rules for lists of chats, shared by the Chats panel and the Ctrl+Tab
// switcher: their order, their names and what a search matches.

export interface SessionRow {
  readonly id: string;
  readonly source?: string;
  readonly model?: string;
  readonly messageCount?: number;
  readonly title?: string;
  readonly pinned: boolean;
  readonly archived: boolean;
  /** A date in words or seconds since 1970; read it with `usedAt`. */
  readonly startedAt?: string;
  readonly lastActivityAt?: string;
}

/** When a chat was last used, in ms. Undefined for a stamp nobody can read. */
export function usedAt({ lastActivityAt, startedAt }: SessionRow): number | undefined {
  const stamp = lastActivityAt ?? startedAt;
  if (stamp === undefined) return undefined;
  const epoch = Number(stamp);
  // The engine counts in seconds, JavaScript in thousandths.
  const ms = Number.isNaN(epoch) ? Date.parse(stamp) : epoch < 1e11 ? epoch * 1000 : epoch;
  return Number.isNaN(ms) || ms <= 0 ? undefined : ms;
}

const [HOUR, DAY] = [3_600_000, 86_400_000];

/** Its age in the room a list has: `now`, `9m`, `3h`, `12d`. */
export function shortAge(at: number | undefined, now: number): string {
  if (at === undefined) return '';
  const age = now - at;
  if (age < 60_000) return 'now';
  if (age < HOUR) return `${Math.floor(age / 60_000)}m`;
  return age < DAY ? `${Math.floor(age / HOUR)}h` : `${Math.floor(age / DAY)}d`;
}

/** The Chats panel's groups: what you pinned, today's, and the rest. */
export function chatGroups(sessions: readonly SessionRow[], now: number) {
  const live = sessions.filter((s) => !s.archived).sort(byRecency);
  const midnight = new Date(now).setHours(0, 0, 0, 0);
  const today = (s: SessionRow) => (usedAt(s) ?? 0) >= midnight;
  return {
    pinned: live.filter((s) => s.pinned),
    today: live.filter((s) => !s.pinned && today(s)),
    earlier: live.filter((s) => !s.pinned && !today(s)),
    archived: sessions.filter((s) => s.archived).sort(byRecency),
  };
}

/** Does a search find this chat? By name, model, source or id. */
export function chatMatches(session: SessionRow, query: string, fallback: string): boolean {
  const { id, source, model } = session;
  return [sessionLabel(session, fallback), id, source, model].join(' ').toLowerCase().includes(query.trim().toLowerCase());
}

/** Latest activity first, or the start for a chat nobody wrote in yet. */
export function byRecency(a: SessionRow, b: SessionRow): number {
  return (b.lastActivityAt ?? b.startedAt ?? '').localeCompare(a.lastActivityAt ?? a.startedAt ?? '');
}

const shortId = (id: string): string => id.replace(/^sess_/, '').slice(0, 6);

/** `deacon` is the engine's own name for the owner's chats. */
export function sessionLabel(session: Pick<SessionRow, 'id' | 'title' | 'source'>, fallback: string): string {
  const from = session.source === 'deacon' ? undefined : session.source;
  return session.title ?? `${from ?? fallback} · ${shortId(session.id)}`;
}

/** How many the switcher shows: what fits without scrolling. */
const SHOWN = 8;

/** Ctrl+Tab's list: the chats opened in this window, latest first (`visited`),
 * then the rest by their last message. */
export function switcherList(
  sessions: readonly SessionRow[],
  visited: readonly string[],
  query: string,
  fallback = '',
): readonly SessionRow[] {
  const rank = (session: SessionRow): number => {
    const at = visited.indexOf(session.id);
    return at === -1 ? visited.length : at;
  };
  const words = query.trim().toLowerCase();
  return sessions
    .filter((session) => !session.archived && sessionLabel(session, fallback).toLowerCase().includes(words))
    .sort((a, b) => rank(a) - rank(b) || byRecency(a, b))
    .slice(0, SHOWN);
}
