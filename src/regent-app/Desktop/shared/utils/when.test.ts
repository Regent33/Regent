import { expect, test } from 'bun:test';
import { dayText, timeText, whenText } from './when';

const now = new Date(2026, 11, 24, 23, 30);

test('days near today are said in a word, by the calendar and not by 24 hours', () => {
  const night = new Date(2026, 11, 25, 0, 15);
  expect(whenText(night, now)).toBe(`Tomorrow, ${timeText(night)}`);
  expect(dayText(new Date(2026, 11, 24, 0, 1), now)).toBe('Today');
  expect(dayText(new Date(2026, 11, 23, 23, 59), now)).toBe('Yesterday');
});

test('other days get their date, and their year when it is another one', () => {
  expect(dayText(new Date(2026, 11, 29), now)).toContain('29');
  expect(dayText(new Date(2026, 11, 29), now)).not.toContain('2026');
  expect(dayText(new Date(2025, 2, 3), now)).toContain('2025');
});
