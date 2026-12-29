import { expect, test } from 'bun:test';
import { around, cursorAt, shown } from './spot';

const word = { x: 100, y: 50, w: 40, h: 20, lines: [], label: 'harbour', mark: 'box' };

test('a thing is its own size, with the cursor hanging off its corner', () => {
  const { x, y, width, height } = shown(word);
  expect([x, y]).toEqual([80, 40]);
  // The cursor lands at the box's lower right; its tag ends about 108 px on.
  expect(width).toBeGreaterThan(40 + 100);
  expect(height).toBeGreaterThan(20 + 60);
});

test('words over two lines are one place', () => {
  const lines = [[366, 363, 153, 20], [87, 383, 280, 20]];
  const { x, y, width, height } = shown({ ...word, mark: 'underline', lines });
  expect([x, y]).toEqual([87, 363]);
  expect(x + width).toBeGreaterThanOrEqual(519);
  expect(y + height).toBeGreaterThan(403);
});

test('a drag is both of its ends; a long name stops growing where its tag does', () => {
  expect(around([[10, 90, 0, 0], [50, 20, 0, 0]])).toEqual({ x: 10, y: 20, width: 40, height: 70 });
  expect(cursorAt({ x: 0, y: 0 }, 'x'.repeat(90))[2]).toBe(272);
});
