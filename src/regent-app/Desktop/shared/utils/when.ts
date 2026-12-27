// A day and a time as a person says them: "Today, 18:00", "Fri, 26 Dec, 10:00".
// The clock and the order of a date are those of this computer, the words those
// of the App's language.
import { language } from '@/shared/i18n/t';

const DAY = 86_400_000;

/** "Yesterday", "Today", "Tomorrow", in the App's language. */
function nearby(days: number): string | undefined {
  if (Math.abs(days) > 1) return undefined;
  const word = new Intl.RelativeTimeFormat(language(), { numeric: 'auto' }).format(days, 'day');
  return word.charAt(0).toLocaleUpperCase(language()) + word.slice(1);
}

/** Whole days from `now` to `then` on the calendar: the night in between counts, not 24 hours. */
function daysAway(then: Date, now: Date): number {
  const midnight = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate());
  return (midnight(then) - midnight(now)) / DAY;
}

export function dayText(then: Date, now: Date): string {
  const near = nearby(daysAway(then, now));
  if (near !== undefined) return near;
  const year = then.getFullYear() === now.getFullYear() ? undefined : 'numeric';
  return then.toLocaleDateString(undefined, { weekday: year === undefined ? 'short' : undefined, day: 'numeric', month: 'short', year });
}

export function timeText(then: Date): string {
  return then.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' });
}

export function whenText(then: Date, now: Date): string {
  return `${dayText(then, now)}, ${timeText(then)}`;
}
