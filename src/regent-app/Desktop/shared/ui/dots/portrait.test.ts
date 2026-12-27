import { expect, test } from 'bun:test';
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

test('a page shows him unless it asks for her, and her mouth moves too', () => {
  const grid = gridFor(1200, 800, 1);
  const show = (who?: Who) => picture('face', grid, true, { who });
  expect(show().radii).toEqual(show('him').radii);
  const her = show('her');
  expect(her.radii).not.toEqual(show('him').radii);
  expect(her.mouth!.sizes(0)).not.toEqual(her.mouth!.sizes(1));
});
