// What Settings says about the model chain, from `model.get`'s answer. A chain
// that quietly shrank to one model is how "fallback doesn't work" looks from
// the outside, so a skipped link must turn the note into a warning.
import { expect, test } from 'bun:test';
import { chainNote } from './useFallbackChain';

test('the deacon summary is shown as is, quiet when every link can run', () => {
  const note = chainNote({
    model: 'nvidia/nvidia/nemotron-3-ultra-550b-a55b',
    summary: 'Fallbacks: openrouter/glm → nvidia/nemotron',
    chain: [{ label: 'nvidia/nemotron' }, { label: 'openrouter/glm' }],
  });
  expect(note).toEqual({ text: 'Fallbacks: openrouter/glm → nvidia/nemotron', warn: false });
});

test('a model skipped for a missing key is a warning, in the deacon words', () => {
  const note = chainNote({
    summary: 'Fallbacks: openrouter/glm (groq/llama skipped: no key (set GROQ_API_KEY))',
    chain: [{ label: 'a' }, { label: 'groq/llama', skipped: 'no key (set GROQ_API_KEY)' }],
  });
  expect(note?.warn).toBe(true);
  expect(note?.text).toContain('groq/llama skipped: no key (set GROQ_API_KEY)');
});

test('an older deacon (no chain in the answer) shows nothing', () => {
  expect(chainNote({ model: 'claude-sonnet-4-6' })).toBeUndefined();
  expect(chainNote(undefined)).toBeUndefined();
  expect(chainNote({ summary: '' })).toBeUndefined();
});
