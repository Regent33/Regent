// The sums of life, against answers known from elsewhere.
import { expect, test } from 'bun:test';
import { amino, AMINO, asRna, change, chosen, codons, cross, filling, foodLevels, hunt, partner, spread } from '../living';

test('the genetic code', () => {
  expect(['AUG', 'UAA', 'UAG', 'UGA', 'UGG', 'GAG', 'GUG', 'UUU', 'AAA', 'GGC', 'CAU', 'AGA', 'AUA', 'CUG', 'UCG'].map(amino).join('')).toBe('M***WEVFKGHRILS');
  const all = [...'UCAG'].flatMap((a) => [...'UCAG'].flatMap((b) => [...'UCAG'].map((c) => amino(a + b + c))));
  expect(all.length).toBe(64);
  expect(new Set(all)).toEqual(new Set(Object.keys(AMINO)));
  // The start of human haemoglobin.
  expect(codons(asRna('ATGGTGCATCTGACTCCTGAGGAG')).map(amino).join('')).toBe('MVHLTPEE');
  expect(partner('ATGC')).toBe('TACG');
});
test('what a mutation does', () => {
  expect(change('CCTGAGGAG', 'CCTGTGGAG')).toEqual({ kind: 'missense', at: 4, more: 0, codon: 1 });
  expect(change('CCTGAG', 'CCAGAG').kind).toBe('silent');
  expect(change('CCTGAG', 'CCTTAG').kind).toBe('nonsense');
  expect(change('CCTGAG', 'CCTTGAG').kind).toBe('shift');
  expect(change('CCTGAG', 'CCTAAAGAG').kind).toBe('insert');
  expect(change('CCT', 'CCT').kind).toBe('none');
});
test('two traits: nine, three, three, one', () => {
  expect(cross('AaBb', 'AaBb').counts).toEqual([9, 3, 3, 1]);
  expect(cross('AaBb', 'aabb').counts).toEqual([4, 4, 4, 4]);
  expect(cross('AABB', 'aabb').counts).toEqual([16, 0, 0, 0]);
  expect(cross('AaBb', 'AaBb').cells[0][3].genes).toBe('AaBb');
});
test('levels of a food web, also when it runs in a ring', () => {
  const l = foodLevels(['Grass', 'Mouse', 'Owl'], [{ eater: 'Mouse', food: 'Grass' }, { eater: 'Owl', food: 'Mouse' }]);
  expect([...l.values()]).toEqual([1, 2, 3]);
  expect([...foodLevels(['A', 'B'], [{ eater: 'A', food: 'B' }, { eater: 'B', food: 'A' }]).values()].every((v) => v <= 8)).toBe(true);
});
test('hunters and hunted come back to where they were', () => {
  const p = { birth: 1, eaten: 0.1, gain: 0.02, death: 0.5 };
  // What stays the same in this system all along.
  const kept = ([x, y]: readonly number[]) => p.gain * x - p.death * Math.log(x) + p.eaten * y - p.birth * Math.log(y);
  const all = hunt(40, 9, p, 30);
  for (const v of all) expect(Math.abs(kept(v) - kept(all[0]))).toBeLessThan(0.01);
});
test('an epidemic ends as its equation says', () => {
  const all = spread(1e-4, 2, 5, 400);
  const over = all[all.length - 1][2];
  // Who is left satisfies s = exp(-R(1 - s)).
  expect(Math.abs(1 - over - Math.exp(-2 * over))).toBeLessThan(1e-3);
  expect(all.every(([s, i, r]) => Math.abs(s + i + r - 1) < 1e-6)).toBe(true);
});
test('growth to a limit, and a trait that wins', () => {
  expect(filling(10, 0.5, 1000, 0)).toBeCloseTo(10);
  expect(filling(10, 0.5, 1000, 100)).toBeCloseTo(1000);
  expect(chosen(0.5, 1, 5).every((v) => v === 0.5)).toBe(true);
  expect(chosen(0.1, 2, 1)[1]).toBeCloseTo(0.2 / 1.1);
});
