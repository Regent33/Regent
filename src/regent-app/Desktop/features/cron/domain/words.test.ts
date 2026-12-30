import { expect, test } from 'bun:test';
import { appOf, whenInText, scheduleText } from './words';

const now = new Date(2026, 11, 26, 9, 0);
/** Whatever the clock of this computer looks like. */
const time = (h: number, m: number) => new Date(2000, 0, 1, h, m).toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' });

test('a schedule in plain words', () => {
  const says = (schedule: string) => scheduleText(schedule, now);
  expect(says('daily 07:30')).toBe(`Every day at ${time(7, 30)}`);
  expect(says('30 7 * * 1-5')).toBe(`Every weekday at ${time(7, 30)}`);
  expect(says('30 7 * * 0,1,3')).toBe(`Mon, Wed, Sun at ${time(7, 30)}`);
  expect(says('15m')).toBe('Every 15 minutes');
  expect(says('1m')).toBe('Every minute');
  expect(says('1h')).toBe('Every hour');
  expect(says('90m')).toBe('Every 90 minutes');
  expect(says('1d')).toBe('Every 24 hours');
  expect(says('3d')).toBe('Every 3 days');
  expect(says('90s')).toBe('Every 90 seconds');
  expect(says(`@${new Date(2026, 11, 27, 10, 0).getTime() / 1000}`)).toBe(`Once, tomorrow, ${time(10, 0)}`);
  expect(says('0 9 1 * *')).toBe('By the cron line 0 9 1 * *');
});

test('a day close by is a small word in a sentence, a date stays as it is', () => {
  expect(whenInText(new Date(2026, 11, 26, 10, 0), now)).toBe(`today, ${time(10, 0)}`);
  expect(whenInText(new Date(2026, 11, 30, 10, 0), now)).toMatch(/^Wed/);
});

test('the chat app a job answers in', () => {
  expect(appOf('telegram:123')).toBe('Telegram');
  expect(appOf(undefined)).toBeUndefined();
});
