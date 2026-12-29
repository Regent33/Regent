import { expect, test } from 'bun:test';
import { priceOf, priceOfId } from './modelPrices';

const prices = { openrouter: { 'openai/gpt-6.1-terra': [1, 5], 'z-ai/glm-5.3-flash': [0.075, 0.25], 'a/b:free': [0, 0], 'openai/gpt-6-luna': [0.1, 0.5] } } as const;

test('a price is told for reading and writing, and only when it is known', () => {
  expect(priceOfId(prices, 'openrouter/openai/gpt-6.1-terra')).toBe('$1 in, $5 out');
  expect(priceOf(prices, 'openrouter', 'z-ai/glm-5.3-flash')).toBe('$0.075 in, $0.25 out');
  expect(priceOf(prices, 'openrouter', 'openai/gpt-6-luna')).toBe('$0.10 in, $0.50 out');
  expect(priceOfId(prices, 'openrouter/a/b:free')).toBe('free');
  expect(priceOfId(prices, 'nvidia/openai/gpt-6.1-terra')).toBeUndefined();
  expect(priceOfId(prices, 'm1')).toBeUndefined();
});
