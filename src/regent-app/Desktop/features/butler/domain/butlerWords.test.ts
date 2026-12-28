import { expect, test } from 'bun:test';
import { lips, loudness } from './lips';
import { nextPage, sameWords, startsOver, wordsOf } from './saidWords';

test('his lips close for an m, open for an a, and a vowel rings on', () => {
  expect(lips('mama', 0)).toBe(0);
  expect(lips('mama', 1)).toBe(1.3);
  expect(lips('at', 1)).toBeCloseTo(0.91);
  expect(lips('am', 1)).toBe(0);
});

test('a voice that goes on after the words still moves his mouth', () => {
  expect(lips('hi', 9)).toBeGreaterThan(0.5);
});

test('silence is 0 and a loud voice is never more than 1', () => {
  expect(loudness(new Uint8Array(128))).toBe(0);
  expect(loudness(new Uint8Array(128).fill(255))).toBe(1);
});

test('an answer that grows is the same answer; another one starts over', () => {
  const said = wordsOf('Two things. The den');
  expect(startsOver(said, wordsOf('Two things. The dentist at eleven.'))).toBe(false);
  expect(sameWords(said, wordsOf('Two things. The dentist at eleven.'))).toBe(3);
  expect(startsOver(said, wordsOf('Done. Friday at nine.'))).toBe(true);
  expect(startsOver([], said)).toBe(true);
});

test('a full page starts again with the sentence that has no room', () => {
  const words = wordsOf('One is here. Two is "there." Three goes on and on');
  expect(nextPage(words, 0, 3)).toBe(3);
  expect(nextPage(words, 0, 9)).toBe(6);
  expect(nextPage(words, 6, 9)).toBe(6); // a single long sentence: nowhere to break
});
