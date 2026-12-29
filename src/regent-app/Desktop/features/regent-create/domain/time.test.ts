import { expect, test } from 'bun:test';
import { type AgoWords, clockText, timeAgo } from './time';

const words: AgoWords = {
  now: 'just now',
  minutes: (n) => `${n} min ago`,
  hours: (n) => `${n} h ago`,
  days: (n) => `${n} d ago`,
};

test('the clock reads minutes, seconds and a tenth', () => {
  expect(clockText(0)).toBe('0:00.0');
  expect(clockText(3200)).toBe('0:03.2');
  expect(clockText(8000)).toBe('0:08.0');
  expect(clockText(65_040)).toBe('1:05.0');
  expect(clockText(3_600_000)).toBe('60:00.0');
  for (const bad of [-5, Number.NaN, Number.POSITIVE_INFINITY]) expect(clockText(bad)).toBe('0:00.0');
});

test('how long ago, in the largest whole unit', () => {
  const now = 1_000_000_000_000;
  const ago = (ms: number) => timeAgo(now - ms, now, words);
  expect(ago(5_000)).toBe('just now');
  expect(ago(44_000)).toBe('just now');
  expect(ago(61_000)).toBe('1 min ago');
  expect(ago(59 * 60_000)).toBe('59 min ago');
  expect(ago(2 * 3_600_000 + 40 * 60_000)).toBe('2 h ago');
  expect(ago(23 * 3_600_000)).toBe('23 h ago');
  expect(ago(3 * 86_400_000)).toBe('3 d ago');
  // A time in the future (a clock that is off) and an unknown time say nothing wrong.
  expect(timeAgo(now + 60_000, now, words)).toBe('just now');
  expect(timeAgo(0, now, words)).toBe('');
});
