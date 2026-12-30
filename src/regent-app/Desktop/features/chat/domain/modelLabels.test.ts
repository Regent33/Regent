// How the composer's model pill and its menu name a model: the provider once.
import { expect, test } from 'bun:test';
import { menuLabels, shortLabel } from './modelLabels';

const NIM = 'nvidia/nvidia/nemotron-3-ultra-550b-a55b';

test('the pill shows the short model name', () => {
  expect(shortLabel('claude-sonnet-4-6')).toBe('Claude Sonnet 4.6');
  expect(shortLabel('openai/gpt-5')).toBe('GPT-5');
  expect(shortLabel(NIM)).toBe('Nemotron 3 Ultra 5…');
});

test('a menu row names the provider once, never nvidia/nvidia', () => {
  expect(menuLabels(NIM)).toEqual({ label: 'Nemotron 3 Ultra 550B A55B', provider: 'nvidia' });
  expect(menuLabels('openrouter/openai/gpt-5')).toEqual({ label: 'GPT-5', provider: 'openrouter/openai' });
  expect(menuLabels('claude-sonnet-4-6')).toEqual({ label: 'Claude Sonnet 4.6' });
});
