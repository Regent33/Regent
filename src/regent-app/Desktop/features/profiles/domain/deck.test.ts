import { expect, test } from 'bun:test';
import { asName, lastCard } from './deck';

test('a name is typed freely and kept in small letters and dashes', () => {
  expect(asName(' My Coach ')).toBe('my-coach');
  expect(asName('José_2')).toBe('jose-2');
  expect(asName('Андрей')).toBe('андрей');
  expect(asName('がくせい')).toBe('がくせい');
  expect(asName('小明')).toBe('小明');
  // The engine says what is wrong with the rest.
  expect(asName('a/b')).toBe('a/b');
});

test('the last card always fills its row', () => {
  for (let cards = 1; cards < 14; cards++) {
    const [columns, rows] = lastCard(cards);
    // Cells taken beside and under the first card; two tall cards share two rows.
    const taken = cards === 2 ? 4 : cards - 1 + columns * rows;
    const rest = taken - 4;
    expect(rest === 0 || (rest > 0 && rest % 3 === 0)).toBe(true);
  }
});
