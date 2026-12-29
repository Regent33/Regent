// A clock face in numbers: which hour or minute lies where, and the other way.
// A time is "HH:MM", as an `<input type="time">` has it.
import { placeLanguage } from '@/shared/i18n/t';

export interface Time {
  readonly hour: number;
  readonly minute: number;
}

export function readTime(value: string): Time | undefined {
  const [, h, m] = /^(\d{1,2}):(\d{2})/.exec(value) ?? [];
  const [hour, minute] = [Number(h), Number(m)];
  return h === undefined || hour > 23 || minute > 59 ? undefined : { hour, minute };
}

export const writeTime = ({ hour, minute }: Time): string =>
  `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`;

/** Degrees from the top, the way a clock turns. */
export const angleOf = (dx: number, dy: number): number => ((Math.atan2(dx, -dy) * 180) / Math.PI + 360) % 360;

/** The hour at `angle`, in the half of the day `hour` is in. */
export const hourAt = (angle: number, hour: number): number => (Math.round(angle / 30) % 12) + (hour >= 12 ? 12 : 0);

/** The minute at `angle`: one of the twelve written ones, or while dragging any. */
export const minuteAt = (angle: number, every: 1 | 5): number => (Math.round(angle / (6 * every)) * every) % 60;

/** `to` as the nearest turn of a hand that stands at `from`: from 350 degrees to
 * 10 it goes on by 20, not back by 340. */
export const turnTo = (from: number, to: number): number => from + ((((to - from) % 360) + 540) % 360) - 180;

/** Whether 3 in the afternoon is written as 3 and not as 15. */
export const halfDays = (): boolean => new Intl.DateTimeFormat(placeLanguage(), { hour: 'numeric' }).resolvedOptions().hour12 === true;

/** The weeks of a month to show, each seven days, beginning on `first` (0 is Sunday). */
export function weeksOf(year: number, month: number, first: number): Date[][] {
  const before = (new Date(year, month, 1).getDay() - first + 7) % 7;
  const days = new Date(year, month + 1, 0).getDate();
  const weeks = Math.ceil((before + days) / 7);
  return Array.from({ length: weeks }, (_, w) => Array.from({ length: 7 }, (_, d) => new Date(year, month, 1 - before + w * 7 + d)));
}

/** A day as an `<input type="date">` has it. */
export const writeDay = (day: Date): string =>
  `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, '0')}-${String(day.getDate()).padStart(2, '0')}`;

export function readDay(value: string): Date | undefined {
  const [, y, m, d] = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value) ?? [];
  return y === undefined ? undefined : new Date(Number(y), Number(m) - 1, Number(d));
}

/** The day a week begins with here; Monday where the web engine can't tell. */
export function firstDay(tag: string): number {
  const locale = new Intl.Locale(tag) as Intl.Locale & { getWeekInfo?: () => { firstDay: number }; weekInfo?: { firstDay: number } };
  return (locale.getWeekInfo?.() ?? locale.weekInfo ?? { firstDay: 1 }).firstDay % 7;
}
