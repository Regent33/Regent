import { expect, test } from 'bun:test';
import { dotAt } from './flat';
import { gridFor } from './grid';
import { picture } from './pictures';
import { COLS, dotSizes, PORTRAITS, ROWS, type Who } from './portrait';

const BOTH = Object.keys(PORTRAITS) as Who[];

for (const who of BOTH) {
  test(`${who} is drawn whole, for a light and a dark page`, () => {
    for (const drawing of [PORTRAITS[who].light, PORTRAITS[who].ink]) expect(atob(drawing).length).toBe((COLS * ROWS) / 2);
  });

  test(`words beside ${who} begin where the hair has ended`, () => {
    const size = dotSizes(PORTRAITS[who], true);
    for (let j = 34; j < 80; j++) {
      for (let i = COLS / 2 - 2 + PORTRAITS[who].hair; i < COLS; i++) expect(size(i, j)).toBe(0);
    }
  });
}

test('words over a mouth stay free of it, however wide it opens', () => {
  const grid = gridFor(940, 560, 1);
  const words = [[0, 0, 940, 560]] as const;
  for (const who of BOTH) {
    for (const page of [{ words }, { said: words }]) {
      const { radii, mouth } = picture('face', grid, false, { who, ...page });
      expect([...radii].every((r) => r === 0)).toBe(true);
      for (const open of [0, 0.5, 1.2]) expect(mouth!.sizes(open).every((r) => r === 0)).toBe(true);
    }
  }
});

test('looking over the edge, both eyes are on the page', () => {
  for (const [width, height] of [[940, 560], [1200, 800], [1900, 1100]] as const) {
    const grid = gridFor(width, height, 1);
    for (const who of BOTH) {
      const [one, other] = picture('face', grid, false, { who, peeks: true }).eyes!;
      for (const [, y] of [one, other]) expect(height - y).toBeGreaterThan(4 * grid.pitch);
      expect(Math.abs((one[0] + other[0]) / 2 - width / 2)).toBeLessThan(10 * grid.pitch);
    }
  }
});

test('a page shows him unless it asks for her, and her mouth moves too', () => {
  const grid = gridFor(1200, 800, 1);
  const show = (who?: Who) => picture('face', grid, true, { who });
  expect(show().radii).toEqual(show('him').radii);
  const her = show('her');
  expect(her.radii).not.toEqual(show('him').radii);
  expect(her.mouth!.sizes(0)).not.toEqual(her.mouth!.sizes(1));
});

test('without a graphics card both faces have their eyes, on a dark and a light page', () => {
  const grid = gridFor(940, 560, 1);
  for (const who of BOTH) {
    for (const ink of [false, true]) {
      const face = picture('face', grid, ink, { who });
      const at = ([x, y]: readonly [number, number]) => {
        const [i, j] = [Math.floor((x - grid.left) / grid.pitch + 1.6), Math.floor((y - grid.top) / grid.pitch - 0.4)];
        return dotAt(face, j * grid.cols + i, grid.left + (i + 0.5) * grid.pitch, grid.top + (j + 0.5) * grid.pitch);
      };
      // Light dots leave the pupil open, dark ones fill it.
      for (const eye of face.eyes!) (ink ? expect(at(eye)).toBeCloseTo(grid.pitch / 2, 1) : expect(at(eye)).toBe(0));
    }
  }
});
