import { expect, test } from 'bun:test';
import { backIntoBox, draftOf, keepDraft } from './drafts';

test('what is written stays per chat, and nothing is kept of an empty box', () => {
  keepDraft('a', { text: 'half a', files: [] });
  expect([draftOf('a').text, draftOf('b').text]).toEqual(['half a', '']);
  keepDraft('a', { text: '', files: [] });
  expect(draftOf('a').text).toBe('');
});

test('messages that waited go back into the box, in their order', () => {
  const file = new File(['x'], 'x.txt');
  keepDraft('a', { text: 'half', files: [] });
  backIntoBox('a', [{ text: 'first' }, { text: 'second', attachments: [file] }]);
  expect(draftOf('a')).toEqual({ text: 'first\n\nsecond\n\nhalf', files: [file] });
});
