// A dead input is three running seconds of exact silence — never a quiet room,
// a muted mic, or a suspended audio engine.
import { expect, test } from 'bun:test';
import { DEAD_SAMPLES, nextDeadCount } from './deadInput';

const run = (peaks: readonly number[], counting = true) =>
  peaks.reduce((count, peak) => nextDeadCount(count, peak, counting), 0);

test('exact silence for three seconds is a dead input', () => {
  expect(run(Array(DEAD_SAMPLES).fill(0))).toBe(DEAD_SAMPLES);
});

test("a silent room's real noise floor is not", () => {
  // The laptop array measured ~2.5e-5 RMS with nobody speaking.
  expect(run(Array(40).fill(2.5e-5))).toBe(0);
});

test('one sample of signal resets the count', () => {
  const peaks = [...Array(DEAD_SAMPLES - 1).fill(0), 0.01, ...Array(DEAD_SAMPLES - 1).fill(0)];
  expect(run(peaks)).toBe(DEAD_SAMPLES - 1);
});

test('samples taken while muted or suspended never count', () => {
  expect(run(Array(100).fill(0), false)).toBe(0);
  expect(nextDeadCount(5, 0, false)).toBe(5);
});
