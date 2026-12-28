// Times as a person reads them. Pure; the words come from the i18n file.

/** `0:03.2`: minutes, seconds and a tenth, for the position in a motion. */
export function clockText(ms: number): string {
  const tenths = Number.isFinite(ms) && ms > 0 ? Math.floor(ms / 100) : 0;
  const minutes = Math.floor(tenths / 600);
  const seconds = (tenths % 600) / 10;
  return `${minutes}:${seconds < 10 ? '0' : ''}${seconds.toFixed(1)}`;
}

export interface AgoWords {
  readonly now: string;
  readonly minutes: (n: number) => string;
  readonly hours: (n: number) => string;
  readonly days: (n: number) => string;
}

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/** `2 h ago`: the largest whole unit. An unknown time (0) says nothing, and a
 * time in the future (a clock that is off) says "just now". */
export function timeAgo(thenMs: number, nowMs: number, words: AgoWords): string {
  if (!Number.isFinite(thenMs) || thenMs <= 0) return '';
  const age = nowMs - thenMs;
  if (age < 45_000) return words.now;
  if (age < HOUR) return words.minutes(Math.max(1, Math.floor(age / MINUTE)));
  if (age < DAY) return words.hours(Math.floor(age / HOUR));
  return words.days(Math.floor(age / DAY));
}
