import { expect, test } from 'bun:test';
import { freeColumn } from './useWindows';

test('a panel opens in the first free column from the left', () => {
  expect(freeColumn([], 360, 1420)).toBe(24);
  expect(freeColumn([{ x: 24, width: 300 }], 360, 1420)).toBe(340);
  // The gap a closed one left, when it is wide enough.
  expect(freeColumn([{ x: 340, width: 360 }], 300, 1420)).toBe(24);
  expect(freeColumn([{ x: 200, width: 360 }], 300, 1420)).toBe(576);
});

test('with no room left it stands at the right edge, never outside', () => {
  expect(freeColumn([{ x: 24, width: 300 }, { x: 340, width: 360 }], 300, 940)).toBe(616);
  expect(freeColumn([], 360, 300)).toBe(24);
});
