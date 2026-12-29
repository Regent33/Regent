import { expect, test } from 'bun:test';
import { type Plan, firstPlan, fromSchedule, nextRun, toSchedule } from './plan';

// A Saturday, after breakfast.
const now = new Date(2026, 11, 26, 9, 0);
const plan = (more: Partial<Plan>): Plan => ({ ...firstPlan(now), ...more });
const next = (text: string, from = now) => {
  const at = nextRun(text, from);
  return at && [at.getFullYear(), at.getMonth() + 1, at.getDate(), at.getHours(), at.getMinutes()].join(' ');
};

test('what is picked becomes what the engine takes', () => {
  expect(toSchedule(plan({ kind: 'daily', time: '07:30' }))).toBe('daily 07:30');
  expect(toSchedule(plan({ kind: 'weekdays', time: '07:30' }))).toBe('30 7 * * 1-5');
  expect(toSchedule(plan({ kind: 'days', time: '18:05', days: [5, 1, 0] }))).toBe('5 18 * * 0,1,5');
  expect(toSchedule(plan({ kind: 'every', count: '15', unit: 'm' }))).toBe('15m');
  expect(toSchedule(plan({ kind: 'every', count: '2', unit: 'h' }))).toBe('2h');
  expect(toSchedule(plan({ kind: 'once', date: '2026-12-31', time: '23:00' }))).toBe(`@${new Date(2026, 11, 31, 23, 0).getTime() / 1000}`);
  expect(toSchedule(plan({ kind: 'custom', line: '  0  9 1 * * ' }))).toBe('0 9 1 * *');
});

test('what is not finished has no schedule', () => {
  for (const half of [
    plan({ kind: 'daily', time: '' }),
    plan({ kind: 'days', days: [] }),
    plan({ kind: 'every', count: '0' }),
    plan({ kind: 'every', count: '1.5' }),
    plan({ kind: 'every', count: '' }),
    plan({ kind: 'once', date: '' }),
    plan({ kind: 'custom', line: ' ' }),
  ]) expect(toSchedule(half)).toBeUndefined();
});

test('a saved job opens as it was picked', () => {
  const saved = ['daily 07:30', '30 7 * * 1-5', '5 18 * * 0,1,5', '15m', '2h', '0 9 1 * *', '*/10 8-17 * * *', '90s', `@${new Date(2027, 0, 2, 8, 15).getTime() / 1000}`];
  for (const text of saved) expect(toSchedule(fromSchedule(text, now))).toBe(text);
  expect(fromSchedule('30 7 * * 1-5', now).kind).toBe('weekdays');
  expect(fromSchedule('5 18 * * 0,1,5', now)).toMatchObject({ kind: 'days', time: '18:05', days: [0, 1, 5] });
  expect(fromSchedule('0 7 * * *', now)).toMatchObject({ kind: 'daily', time: '07:00' });
  expect(fromSchedule('1d', now)).toMatchObject({ kind: 'every', count: '24', unit: 'h' });
  expect(fromSchedule('0 9 1 * *', now)).toMatchObject({ kind: 'custom', line: '0 9 1 * *' });
  expect(fromSchedule('0 9 * * mon', now)).toMatchObject({ kind: 'custom' });
});

test('the next time, as the engine will count it', () => {
  expect(next('daily 07:30')).toBe('2026 12 27 7 30');
  expect(next('daily 09:01')).toBe('2026 12 26 9 1');
  expect(next('15m')).toBe('2026 12 26 9 15');
  expect(next('30 7 * * 1-5')).toBe('2026 12 28 7 30');
  expect(next('30 7 * * MON-FRI')).toBe('2026 12 28 7 30');
  expect(next('0 9 * * 7')).toBe('2026 12 27 9 0');
  expect(next('*/15 * * * *')).toBe('2026 12 26 9 15');
  expect(next('0 9 1 mar *')).toBe('2027 3 1 9 0');
  expect(next('0 9 29 2 *')).toBe('2028 2 29 9 0');
  // Both a day of the month and a weekday: either will do.
  expect(next('0 9 1 * 1')).toBe('2026 12 28 9 0');
  expect(next(`@${now.getTime() / 1000 + 60}`)).toBe('2026 12 26 9 1');
});

test('a time that never comes has none', () => {
  for (const bad of ['', '@1000', '0 7 31 2 *', '60 7 * * *', '0 24 * * *', '0 7 * * 8', '0 7 * * 5-1', '*/0 * * * *', '0 7 * *', 'tomorrow', '0m', 'every day at 7 please'])
    expect(nextRun(bad, now)).toBeUndefined();
});
