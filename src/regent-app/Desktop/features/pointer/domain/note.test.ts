import { expect, test } from 'bun:test';
import { keep, layNotes, type Noted } from './note';

const screen = { width: 1280, height: 800 };
const at = (x: number, y: number, note = 'Click this one', first = false): Noted => ({
  x, y, w: 80, h: 24, lines: [], line: null, mark: 'box', label: 'thing', note, first,
});
const apart = (a: { x: number; y: number; width: number; height: number }, b: typeof a) =>
  a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;

test('notes stay up together until the next answer', () => {
  const one = at(100, 100, 'Open Layout', true);
  const two = at(300, 100, 'Then Orientation');
  expect(keep([], one)).toEqual([one]);
  expect(keep([one], two)).toEqual([one, two]);
  // Pointing at something with no note leaves the notes that are up.
  expect(keep([one, two], at(500, 100, ''))).toEqual([one, two]);
  const next = at(50, 50, 'Now this', true);
  expect(keep([one, two], next)).toEqual([next]);
  expect(keep([one], at(50, 50, '', true))).toEqual([]);
});

test('a note is beside its thing, off it, and on the screen', () => {
  // The middle, each edge and each corner.
  for (const x of [45, 640, 1235]) {
    for (const y of [20, 400, 780]) {
      const [card] = layNotes([at(x, y)], screen);
      expect(card.x).toBeGreaterThanOrEqual(0);
      expect(card.y).toBeGreaterThanOrEqual(0);
      expect(card.x + card.width).toBeLessThanOrEqual(screen.width);
      expect(card.y + card.height).toBeLessThanOrEqual(screen.height);
      expect(apart(card, { x: x - 40, y: y - 12, width: 80, height: 24 })).toBe(true);
    }
  }
});

test('no note covers another, nor something it was put up to explain', () => {
  // A toolbar: five buttons side by side.
  const row = [0, 1, 2, 3, 4].map((i) => at(300 + i * 100, 60, `Step number ${i + 1}`));
  const cards = layNotes(row, screen);
  cards.forEach((card, i) => {
    for (const other of cards.slice(0, i)) expect(apart(card, other)).toBe(true);
    for (const one of row.slice(0, i + 1)) {
      expect(apart(card, { x: one.x - 40, y: one.y - 12, width: 80, height: 24 })).toBe(true);
    }
  });
});

test('a note that is up never moves when another joins it', () => {
  const [a, b] = [at(400, 300), at(520, 300)];
  expect(layNotes([a, b], screen)[0]).toEqual(layNotes([a], screen)[0]);
});

test('a long note wraps instead of running on', () => {
  const [card] = layNotes([at(400, 300, 'x'.repeat(60))], screen);
  const [short] = layNotes([at(400, 300, 'Go')], screen);
  expect(card.width).toBeLessThanOrEqual(260);
  expect(card.height).toBeGreaterThan(short.height);
  // Letters twice as wide take twice the room.
  expect(layNotes([at(400, 300, '設定を開く')], screen)[0].width).toBeGreaterThan(layNotes([at(400, 300, 'abcde')], screen)[0].width);
});
