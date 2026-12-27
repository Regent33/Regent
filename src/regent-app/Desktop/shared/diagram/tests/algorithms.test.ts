// What the computer science drawings rest on, checked against answers worked out by hand.
import { describe, expect, test } from 'bun:test';
import { calls, cheapest, decide, halving, lookFor, namesIn, placeOf, readLogic, searchTree } from '../algorithms';

const table = (text: string) => {
  const l = readLogic(text)!;
  const names = namesIn(l);
  return Array.from({ length: 2 ** names.length }, (_, row) => (decide(l, (n) => ((row >> (names.length - 1 - names.indexOf(n))) & 1) === 1) ? 1 : 0)).join('');
};

describe('logic', () => {
  for (const [text, want] of [
    ['A AND B', '0001'], ['A or B', '0111'], ['A ^ B', '0110'], ['NOT A', '10'], ['A NAND B', '1110'], ['A nor B', '1000'],
    ['A OR B AND C', '00011111'], ['(A OR B) AND C', '00010101'], ['Q = !(A && B) || C', '11111101'], ['A AND B AND C', '00000001'],
  ] as const) test(text, () => expect(table(text)).toBe(want));
  test('three of the same are one gate; brackets keep theirs', () => {
    expect((readLogic('A AND B AND C') as { of: unknown[] }).of.length).toBe(3);
    expect((readLogic('(A AND B) AND C') as { of: unknown[] }).of.length).toBe(2);
  });
  test('what is no logic is refused', () => { for (const t of ['', 'A AND', '(A', 'AND', 'A B', ')']) expect(readLogic(t)).toBeUndefined(); });
});

test('a search tree finds by going left and right', () => {
  const tree = searchTree([50, 30, 70, 20, 40, 60, 80, 30]);
  expect(lookFor(tree, 60)).toEqual([50, 70, 60]);
  expect(lookFor(tree, 45)).toEqual([50, 30, 40]);
});

test('halving a list', () => {
  const list = [2, 5, 8, 12, 16, 23, 38, 56, 72, 91];
  expect(halving(list, 23).map((s) => list[s.mid])).toEqual([16, 56, 23]);
  expect(halving(list, 24).map((s) => list[s.mid])).toEqual([16, 56, 23, 38]);
});

test('the cheapest way is not the one with the fewest stops', () => {
  const ways = [{ from: 'A', to: 'D', cost: 9 }, { from: 'A', to: 'B', cost: 2 }, { from: 'B', to: 'C', cost: 3 }, { from: 'D', to: 'C', cost: 1 }];
  expect(cheapest(ways, 'A', 'D')).toEqual({ path: ['A', 'B', 'C', 'D'], cost: 6 });
  expect(cheapest(ways, 'A', 'Z')).toBeUndefined();
});

test('a function that calls itself', () => {
  expect(calls(5, [1, 2], 1, 'add').gives).toBe(5);
  expect(calls(5, [1], 1, 'multiply').gives).toBe(120);
  const count = (c: ReturnType<typeof calls>): number => 1 + c.calls.reduce((a, k) => a + count(k), 0);
  expect(count(calls(5, [1, 2], 1, 'add'))).toBe(15);
});

test('the place in a hash table', () => { expect(placeOf('Mia', 5)).toBe((77 + 105 + 97) % 5); });
