// How the Call voice panel words a voice and a test result.
import { expect, test } from 'bun:test';
import { keyInUse, keyRows, nextKeyVar, testLine, voiceLabel } from './useCallVoice';

test('a voice reads as its name, then how the provider describes it', () => {
  expect(voiceLabel({ id: 'abc', name: 'Rachel', detail: 'american · female · premade' })).toBe(
    'Rachel · american · female · premade',
  );
  expect(voiceLabel({ id: 'abc', name: '', detail: '' })).toBe('abc');
});

test('a test result names the provider and its time', () => {
  expect(testLine('Cartesia', 412)).toBe('Cartesia answered in 412 ms');
});

const fish = {
  id: 'fish',
  label: 'Fish Audio',
  models: ['s2.1-pro'],
  key_var: 'FISH_API_KEY',
  has_key: true,
  keys: [
    { slot: 1, masked: '****aaaa' },
    { slot: 3, masked: '****cccc' },
  ],
};

test('saved keys become rows to replace or remove, and Add key fills the first gap', () => {
  expect(keyRows(fish).map((r) => [r.name, r.label, r.masked])).toEqual([
    ['FISH_API_KEY', 'Fish Audio key', '****aaaa'],
    ['FISH_API_KEY_3', 'Fish Audio key 3', '****cccc'],
  ]);
  expect(nextKeyVar(fish)).toBe('FISH_API_KEY_2');
  const none = { ...fish, has_key: false, keys: [] };
  expect(keyRows(none)).toEqual([{ name: 'FISH_API_KEY', label: 'Fish Audio key', set: false, group: 'speech' }]);
});

test('the key in use is the chosen one, or the first saved when it is empty', () => {
  const status = { provider: 'fish', voice: '', model: '', providers: [fish] };
  expect(keyInUse({ ...status, key: 3 }, fish)).toBe(3);
  expect(keyInUse({ ...status, key: 2 }, fish)).toBe(1);
});
