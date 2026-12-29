import { expect, test } from 'bun:test';
import { angleOf, firstDay, hourAt, minuteAt, readDay, readTime, turnTo, weeksOf, writeDay, writeTime } from './clock';

test('a time is read and written as the field has it', () => {
  expect(readTime('09:05')).toEqual({ hour: 9, minute: 5 });
  for (const none of ['', '24:00', '9', '12:60']) expect(readTime(none)).toBeUndefined();
  expect(writeTime({ hour: 7, minute: 30 })).toBe('07:30');
});

test('a place on the face is an hour or a minute', () => {
  expect(angleOf(0, -10)).toBe(0);
  expect(angleOf(10, 0)).toBe(90);
  expect(angleOf(-10, 0)).toBe(270);
  expect([hourAt(90, 9), hourAt(90, 15), hourAt(359, 9), hourAt(0, 13)]).toEqual([3, 15, 0, 12]);
  expect([minuteAt(92, 5), minuteAt(92, 1), minuteAt(359, 5), minuteAt(357, 1)]).toEqual([15, 15, 0, 0]);
});

test('a hand takes the short way round', () => {
  expect(turnTo(350, 10)).toBe(370);
  expect(turnTo(10, 350)).toBe(-10);
  expect(turnTo(370, 90)).toBe(450);
});

test('a month is shown in whole weeks', () => {
  const weeks = weeksOf(2026, 1, 1); // February 2026 begins on a Sunday
  expect(weeks.map((week) => week.length)).toEqual([7, 7, 7, 7, 7]);
  expect(writeDay(weeks[0]![0]!)).toBe('2026-01-26');
  expect(weeksOf(2026, 1, 0)).toHaveLength(4);
  expect(writeDay(readDay('2026-12-27')!)).toBe('2026-12-27');
  expect(readDay('27.12.')).toBeUndefined();
  expect([firstDay('en-US'), firstDay('de-DE')]).toEqual([0, 1]);
});
