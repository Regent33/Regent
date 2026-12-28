// A schedule as a person says it: "Every weekday at 7:30". The clock is this
// computer's, the words are the App's language.
import { language, t } from '@/shared/i18n/t';
import { dayText, timeText, whenText } from '@/shared/utils/when';
import { fromSchedule, period } from './plan';

/** Monday first. */
export const WEEK = [1, 2, 3, 4, 5, 6, 0] as const;

/** "Mon", in the App's language; Sunday is 0. */
export function weekday(day: number, width: 'short' | 'long' = 'short'): string {
  // The first of January 2023 was a Sunday.
  return new Intl.DateTimeFormat(language(), { weekday: width }).format(new Date(2023, 0, 1 + day));
}

/** A time inside a sentence: "tomorrow, 7:30", but "Fri, 26 Dec, 10:00". */
export function whenInText(then: Date, now: Date): string {
  const text = whenText(then, now);
  // Only the days close by are words without a number.
  return /\d/.test(dayText(then, now)) ? text : text.charAt(0).toLocaleLowerCase(language()) + text.slice(1);
}

function everyText(seconds: number): string {
  const s = t().cron.when;
  if (seconds === 60) return s.everyMinute;
  if (seconds === 3600) return s.everyHour;
  const [size, unit] = seconds > 86_400 && seconds % 86_400 === 0 ? [86_400, 'day'] : seconds % 3600 === 0 ? [3600, 'hour'] : seconds % 60 === 0 ? [60, 'minute'] : [1, 'second'];
  return s.every(new Intl.NumberFormat(language(), { style: 'unit', unit, unitDisplay: 'long' }).format(seconds / size), unit);
}

export function scheduleText(schedule: string, now: Date): string {
  const s = t().cron.when;
  const seconds = period(schedule);
  if (seconds !== undefined) return everyText(seconds);
  const plan = fromSchedule(schedule, now);
  const [hour = 0, minute = 0] = plan.time.split(':').map(Number);
  const time = timeText(new Date(2000, 0, 1, hour, minute));
  switch (plan.kind) {
    case 'daily':
      return s.daily(time);
    case 'weekdays':
      return s.weekdays(time);
    case 'days': {
      const names = WEEK.filter((day) => plan.days.includes(day)).map((day) => weekday(day));
      return s.days(new Intl.ListFormat(language(), { type: 'unit', style: 'short' }).format(names), time);
    }
    case 'once':
      return s.once(whenInText(new Date(Number(schedule.slice(1)) * 1000), now));
    default:
      return s.line(schedule);
  }
}

/** "Telegram", from "telegram:123". */
export function appOf(target: string | undefined): string | undefined {
  const app = target?.split(':')[0];
  return app ? app.charAt(0).toUpperCase() + app.slice(1) : undefined;
}
