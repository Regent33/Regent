import { expect, test } from 'bun:test';
import { findMatches, nextMatch, startAt } from './findText';

/** One paragraph per inner list; its strings are the text nodes in it. */
const pieces = (...blocks: string[][]) =>
  blocks.flatMap((texts, block) => texts.map((text) => ({ text, block })));

const at = (from: [number, number], to: [number, number]) => ({
  from: { piece: from[0], offset: from[1] },
  to: { piece: to[0], offset: to[1] },
});

test('finds every match, whatever its case, in reading order', () => {
  expect(findMatches(pieces(['Deploy the app'], ['Then deploy again']), 'deploy')).toEqual([
    at([0, 0], [0, 6]),
    at([1, 5], [1, 11]),
  ]);
});

test('a match runs across bold and links, but never from one paragraph into the next', () => {
  expect(findMatches(pieces(['the ', 'main', ' branch']), 'the main branch')).toEqual([at([0, 0], [2, 7])]);
  expect(findMatches(pieces(['the end'], ['game']), 'endgame')).toEqual([]);
});

test('a space matches the line break the reader sees as a space', () => {
  expect(findMatches(pieces(['two\nwords']), 'two words')).toEqual([at([0, 0], [0, 9])]);
});

test('what is typed is text, not a pattern, and nothing typed finds nothing', () => {
  expect(findMatches(pieces(['cost is $5.00 (net)']), '$5.00 (')).toEqual([at([0, 8], [0, 15])]);
  expect(findMatches(pieces(['a-b/c']), '-b/')).toEqual([at([0, 1], [0, 4])]);
  expect(findMatches(pieces(['a b']), '')).toEqual([]);
  expect(findMatches(pieces(['a b']), '  ')).toEqual([]);
});

test('letters that change length in lower case do not shift the match', () => {
  expect(findMatches(pieces(['İİ find me']), 'find')).toEqual([at([0, 3], [0, 7])]);
});

test('moving wraps around both ends', () => {
  expect(nextMatch(2, 3, 1)).toBe(0);
  expect(nextMatch(0, 3, -1)).toBe(2);
  expect(nextMatch(0, 0, 1)).toBe(-1);
});

test('starts at the first match on screen or below it, else the closest one above', () => {
  // Lower edges of the matches, measured from the top of the visible part.
  const land = (...bottoms: number[]) => startAt(bottoms.length, (i) => bottoms[i]);
  expect(land(-400, -20, 30, 900)).toBe(2);
  expect(land(30, 900)).toBe(0);
  expect(land(-400, -20)).toBe(1);
  expect(land()).toBe(-1);
});
