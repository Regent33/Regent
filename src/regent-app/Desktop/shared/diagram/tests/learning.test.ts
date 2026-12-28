// The small learners behind the drawings, against answers known from elsewhere.
import { describe, expect, test } from 'bun:test';
import { convolve, descend, editTable, fitted, huffman, kmeans, learnWay, missOnNew, nearest, roc, separate, softmax } from '../learning';

test('gradient descent halves its way down a parabola', () => {
  expect(descend((x) => x * x, 4, 0.25, 3).map((v) => Math.round(v * 1e4) / 1e4)).toEqual([4, 2, 1, 0.5]);
  expect(descend((x) => x * x, 4, 30, 50).every(Number.isFinite)).toBe(true);
});

test('k-means finds two clear groups', () => {
  const { rounds, group } = kmeans([{ x: 0, y: 0 }, { x: 1, y: 0 }, { x: 0, y: 100 }, { x: 10, y: 1000 }, { x: 11, y: 1000 }, { x: 10, y: 900 }], 2);
  expect(group).toEqual([0, 0, 0, 1, 1, 1]);
  const last = rounds[rounds.length - 1];
  expect(Math.round(last[1].x * 100) / 100).toBe(10.33);
  expect(Math.round(last[1].y)).toBe(967);
});

test('the nearest ones vote', () => {
  const all = [{ x: 1, y: 1, group: 'cat' }, { x: 2, y: 1, group: 'cat' }, { x: 8, y: 9, group: 'dog' }, { x: 9, y: 9, group: 'dog' }];
  expect(nearest(all, { x: 2, y: 2 }, 3)).toMatchObject({ says: 'cat', votes: 2 });
});

test('a border between two groups that can be told apart', () => {
  const s = separate([{ x: 1, y: 5, group: 'a' }, { x: 2, y: 7, group: 'a' }, { x: 6, y: 1, group: 'b' }, { x: 7, y: 3, group: 'b' }]);
  expect(s.right).toBe(4);
  expect(s.chance({ x: 0, y: 9 })).toBeGreaterThan(0.9);
});

test('a straight line through points on a line; by heart is worse on new points', () => {
  const line = fitted([{ x: 1, y: 3 }, { x: 2, y: 5 }, { x: 5, y: 11 }], 1);
  expect(line(10)).toBeCloseTo(21, 4);
  const noisy = [0.3, 0.9, 2.2, 2.8, 4.3, 4.9, 6.2, 6.8].map((y, x) => ({ x, y }));
  expect(missOnNew(noisy, 7)).toBeGreaterThan(missOnNew(noisy, 1));
});

test('area under the ROC curve', () => {
  // One of the four pairs of yes and no stands the wrong way round.
  expect(roc([{ score: 0.9, yes: true }, { score: 0.7, yes: false }, { score: 0.6, yes: true }, { score: 0.2, yes: false }]).area).toBe(0.75);
  expect(roc([{ score: 0.5, yes: true }, { score: 0.5, yes: false }]).area).toBe(0.5);
});

test('temperature', () => {
  expect(softmax([1, 1], 1)).toEqual([0.5, 0.5]);
  expect(softmax([2, 1], 0.1)[0]).toBeGreaterThan(0.99);
  expect(softmax([1000, 0], 1)[0]).toBe(1);
});

test('a filter over a picture', () => {
  expect(convolve([[0, 0, 1], [0, 0, 1], [0, 0, 1]], [[-1, 1], [-1, 1]])).toEqual([[0, 2], [0, 2]]);
});

describe('a map', () => {
  test('the way goes around walls and traps', () => {
    const { way } = learnWay(['S#G', '.X.', '...']);
    expect(way.map((p) => `${p.x}${p.y}`)).toEqual(['00', '01', '02', '12', '22', '21', '20']);
  });
  test('without a way it stays', () => expect(learnWay(['S#G']).way).toEqual([{ x: 0, y: 0 }]));
});

test('Huffman gives the shortest code', () => {
  const { codes } = huffman('abracadabra');
  expect(codes.reduce((a, c) => a + c.count * c.code.length, 0)).toBe(23);
  expect(codes[0]).toMatchObject({ letter: 'a', count: 5 });
  // No code is the beginning of another.
  for (const a of codes) for (const b of codes) if (a !== b) expect(b.code.startsWith(a.code)).toBe(false);
});

test('from kitten to sitting it takes three changes', () => {
  const { table, way } = editTable('kitten', 'sitting');
  expect(table[6][7]).toBe(3);
  expect([way[0], way[way.length - 1]]).toEqual([{ x: 0, y: 0 }, { x: 7, y: 6 }]);
});
