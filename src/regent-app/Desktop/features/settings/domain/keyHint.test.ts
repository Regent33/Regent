import { describe, expect, test } from 'bun:test';
import { toKey } from '../viewmodels/useApiKeys';
import { keyHintLine } from './keyHint';

describe('what to paste in an API key row', () => {
  test('a provider key says what it looks like and links its keys page', () => {
    const key = toKey({
      name: 'NVIDIA_API_KEY',
      label: 'NVIDIA (NIM)',
      group: 'llm',
      hint: { shape: 'nvapi-…', url: 'https://build.nvidia.com/settings/api-keys' },
    })!;
    expect(keyHintLine(key)).toEqual({
      text: 'Looks like nvapi-…',
      url: 'https://build.nvidia.com/settings/api-keys',
    });
  });

  test('a key with no fixed prefix still links where to get one', () => {
    const key = toKey({ name: 'MISTRAL_API_KEY', group: 'llm', hint: { shape: null, url: 'https://x.test/keys' } })!;
    expect(keyHintLine(key)).toEqual({ text: 'No fixed prefix', url: 'https://x.test/keys' });
  });

  test('the Ollama key says it is for the cloud service only, in both places', () => {
    for (const group of ['llm', 'local']) {
      const key = toKey({ name: 'OLLAMA_API_KEY', group, hint: { shape: null, url: 'https://ollama.com/settings/keys' } })!;
      expect(keyHintLine(key)?.text).toBe(
        "Only for Ollama's cloud service (ollama.com). Local Ollama on this PC needs no key.",
      );
      expect(keyHintLine(key)?.url).toBe('https://ollama.com/settings/keys');
    }
  });

  test('a server you run says a key is usually not needed; other keys say nothing', () => {
    const local = toKey({ name: 'LMSTUDIO_API_KEY', group: 'local', hint: { shape: null, url: null } })!;
    expect(keyHintLine(local)).toEqual({ text: 'Only if you put a key on your own server. Most need none.' });
    expect(keyHintLine(toKey({ name: 'SLACK_BOT_TOKEN', group: 'messaging' })!)).toBeUndefined();
    // A non-https link is never offered.
    const odd = toKey({ name: 'X_API_KEY', group: 'llm', hint: { shape: 'x-…', url: 'javascript:alert(1)' } })!;
    expect(keyHintLine(odd)).toEqual({ text: 'Looks like x-…' });
  });
});
