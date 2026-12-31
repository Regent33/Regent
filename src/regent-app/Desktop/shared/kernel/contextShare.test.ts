import { expect, test } from 'bun:test';
import { biggest, contextParts, soonShorter, percent } from '../../../../shared/contracts/contextShare';

const parts = { tools: 16_300, results: 128_400, memory: 0, brand_new: 200 };

test('the biggest first, then what is free and what is kept for shortening: together the whole window', () => {
  const shown = contextParts({ used: 144_900, max: 400_000, compact_at: 340_000, parts });
  expect(shown.map((p) => p.id)).toEqual(['results', 'tools', 'brand_new', 'free', 'kept']);
  expect(shown.reduce((sum, p) => sum + p.tokens, 0)).toBe(400_000);
  expect(shown.map((p) => percent(p.share))).toEqual(['32.1%', '4.1%', '<0.1%', '48.8%', '15.0%']);
  expect(shown[2]?.color).not.toBeUndefined();
  expect(shown[3]?.color).toBeUndefined();
});

test('past the point of shortening nothing is negative, and without a window nothing is made up', () => {
  const full = contextParts({ used: 390_000, max: 400_000, compact_at: 340_000, parts: { results: 390_000 } });
  expect(full.map((p) => [p.id, p.tokens])).toEqual([['results', 390_000], ['kept', 10_000]]);
  expect(contextParts({ used: 10, max: 100, compact_at: null, parts: { you: 10 } }).map((p) => p.id)).toEqual(['you', 'free']);
  expect(contextParts({ parts: { instructions: 7_000 } })).toEqual([]);
});

test('a long list ends in one line for the rest', () => {
  const tools = Array.from({ length: 12 }, (_, i) => ({ name: `t${i}`, est_tokens: i }));
  const shown = biggest(tools, (n) => `${n} others`, 3);
  expect(shown.map((e) => e.name)).toEqual(['t11', 't10', 't9', '9 others']);
  expect(shown.reduce((sum, e) => sum + e.est_tokens, 0)).toBe(66);
  expect(biggest(tools.slice(0, 4), String, 3)).toHaveLength(4); // one more line says it all
});

test('the warning comes at the point where Regent shortens, not at a full window', () => {
  const at = (used: number, compact_at?: number | null) => soonShorter({ used, max: 131_072, compact_at });
  expect([65_535, 65_536, 70_000].map((used) => at(used, 65_536))).toEqual([false, true, true]);
  // Switched off, or it gave up: nothing to warn of, however full.
  expect(at(130_000, null)).toBe(false);
});
