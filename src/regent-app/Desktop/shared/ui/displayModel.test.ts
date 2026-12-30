// The owner's status bar read `nvidia/nvidia/nemotron-…`: the canonical id is
// `<provider>/<model id>` and NVIDIA's own model ids start with `nvidia/`. The
// id stays whole for routing; only what is SHOWN names the provider once.
import { expect, test } from 'bun:test';
import { displayModel } from './displayModel';

test('a provider that is also the model id prefix is shown once', () => {
  expect(displayModel('nvidia/nvidia/nemotron-3-ultra-550b-a55b')).toBe('nvidia/nemotron-3-ultra-550b-a55b');
  expect(displayModel('openrouter/openrouter/auto')).toBe('openrouter/auto');
});

test('every other id is left exactly as it is', () => {
  expect(displayModel('openrouter/openai/gpt-5')).toBe('openrouter/openai/gpt-5');
  expect(displayModel('groq/llama-3.3-70b')).toBe('groq/llama-3.3-70b');
  expect(displayModel('claude-sonnet-4-6')).toBe('claude-sonnet-4-6');
  expect(displayModel('nvidia/nemotron')).toBe('nvidia/nemotron');
  expect(displayModel('')).toBe('');
});
