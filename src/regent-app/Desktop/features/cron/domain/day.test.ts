import { expect, test } from 'bun:test';
import { halfHours } from './day';

const now = new Date(2026, 11, 24, 13, 10);
const at = (h: number, m: number, day = 24) => new Date(2026, 11, day, h, m).getTime() / 1000;
const job = (name: string, more: object) => ({ id: name, name, prompt: '', enabled: true, ...more });

test("today's runs land in their half hour, before and after now", () => {
  const day = halfHours([
    job('brief', { lastRunAt: at(7, 30), nextRunAt: at(7, 30, 25) }),
    job('tidy', { nextRunAt: at(18, 5) }),
    job('off', { nextRunAt: at(20, 0), enabled: false }),
  ], now);
  expect(day).toHaveLength(48);
  expect(day[15]).toEqual({ past: true, jobs: ['brief'] });
  expect(day[36]).toEqual({ past: false, jobs: ['tidy'] });
  expect(day.flatMap((d) => d.jobs)).toEqual(['brief', 'tidy']);
  expect(day[26]!.past).toBe(false);
});
