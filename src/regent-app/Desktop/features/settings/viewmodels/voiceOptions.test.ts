import { expect, test } from 'bun:test';
import { whisperLangs } from './voiceOptions';

test('the languages Whisper can be held to are named in the App’s own, automatic first', () => {
  const langs = whisperLangs();
  expect(langs[0]).toEqual({ value: '', label: 'Auto-detect' });
  expect(langs.slice(1).map((l) => l.label)).toEqual(['English', 'Chinese', 'Japanese', 'Korean', 'Spanish', 'French', 'German']);
});
