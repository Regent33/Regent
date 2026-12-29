import { expect, test } from 'bun:test';
import { mixtures, toName, withMixture, withoutMixture } from './mixtures';

const raw = { wise: { proposers: ['groq/a', 'groq/b'], aggregator: 'groq/c', max_proposers: 2 } };

test('a mixture is read as who answers and who writes the end', () => {
  expect(mixtures(raw)).toEqual([{ name: 'wise', answers: ['groq/a', 'groq/b'], final: 'groq/c' }]);
  expect(mixtures(undefined)).toEqual([]);
  expect(mixtures({ broken: null })).toEqual([{ name: 'broken', answers: [], final: '' }]);
});

test('adding and removing one leaves the others as they are', () => {
  const both = withMixture(raw, { name: 'quick', answers: ['groq/a'], final: 'groq/a' });
  expect(both.wise).toEqual(raw.wise);
  expect(both.quick).toEqual({ proposers: ['groq/a'], aggregator: 'groq/a' });
  expect(withoutMixture(both, 'quick')).toEqual(raw);
});

test('a name is one word without a dot', () => {
  expect(toName('  My wise. Ones ')).toBe('my-wise-ones');
});
