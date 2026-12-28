import { expect, test } from 'bun:test';
import { oneShot } from './oneShot';

test('a one-shot flag is true once after it is set', () => {
  const read = oneShot();
  expect(read.take()).toBe(false);
  read.set();
  expect(read.peek()).toBe(true); // only looked at: still there to take
  expect(read.take()).toBe(true);
  expect(read.take()).toBe(false); // a follow-up turn: not read again
});
