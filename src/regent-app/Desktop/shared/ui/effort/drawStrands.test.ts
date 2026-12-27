import { expect, test } from 'bun:test';
import { STRANDS, strandAt } from './drawStrands';

const along = (place: number, t = 0) => STRANDS.map((lane) => strandAt(lane, place, t));

test('the strands leave as one, part, and come back together at the thumb', () => {
  const wide = (place: number) => Math.max(...along(place)) - Math.min(...along(place));
  expect(wide(0)).toBe(0);
  expect(wide(1)).toBe(0);
  expect(wide(0.55)).toBeGreaterThan(24);
});

test('they stay in their room: under the card\'s text and off the level names', () => {
  for (let t = 0; t < 12; t += 0.25) {
    for (let place = 0; place <= 1; place += 0.05) {
      for (const y of along(place, t)) {
        expect(y).toBeGreaterThan(-20);
        expect(y).toBeLessThan(27);
      }
    }
  }
});
