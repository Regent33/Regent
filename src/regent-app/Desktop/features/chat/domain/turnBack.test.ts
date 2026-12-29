import { expect, test } from 'bun:test';
import type { TranscriptItem } from '@/shared/kernel/transcript';
import { askedAt, attachedPaths, storedId } from './turnBack';

const user = (text: string): TranscriptItem => ({ kind: 'user', text });
const said = (text: string): TranscriptItem => ({ kind: 'assistant', text, streaming: false });
const rows = [
  { id: 1, role: 'user', text: 'hi' },
  { id: 2, role: 'assistant', text: 'hi' },
  { id: 3, role: 'user', text: 'look\n\n[attached file: C:\\s\\a b.png]\n\n[The user has notes.md open in the editor.]' },
  { id: 4, role: 'assistant', text: 'seen' },
  { id: 5, role: 'user', text: 'hi' },
  { id: 6, role: 'assistant', text: 'hello again' },
];
const items = [user('hi'), said('hi'), user('look'), said('seen'), user('hi'), said('hello again')];

test('a bubble finds its own saved message, also when the same words were sent twice', () => {
  expect(storedId(rows, items, 0)).toBe(1);
  expect(storedId(rows, items, 2)).toBe(3);
  expect(storedId(rows, items, 4)).toBe(5);
});

test('a message that was never saved has none, and an answer is no message of yours', () => {
  expect(storedId(rows, [...items, user('new')], 6)).toBeUndefined();
  expect(storedId(rows, items, 1)).toBeUndefined();
  expect(storedId([], items, 0)).toBeUndefined();
});

test('its files come along again, by their full path', () => {
  expect(attachedPaths(rows[2].text)).toEqual(['C:\\s\\a b.png']);
  expect(attachedPaths('no files [attached file: in a sentence] here')).toEqual([]);
});

test('an answer knows which message asked for it', () => {
  expect(askedAt(items, 3)).toBe(2);
  expect(askedAt(items, 5)).toBe(4);
  expect(askedAt([said('x')], 0)).toBe(-1);
});

const news = '[System note — background job update, not yet seen by the user:\n- "build the site" is running]\n\n';

test('a message with job news in front is found, never the older one with the same words', () => {
  const chat = [user('continue'), said('a'), user('and the title?'), said('b'), user('continue'), said('c')];
  const saved = (last: string) => [
    { id: 1, role: 'user', text: 'continue' },
    { id: 2, role: 'user', text: 'and the title?' },
    { id: 3, role: 'user', text: last },
  ];
  expect(storedId(saved(`${news}continue`), chat, 4)).toBe(3);
  // Written in a way nobody here knows: none, not the first one with all that came after it.
  expect(storedId(saved('something else around continue'), chat, 4)).toBeUndefined();
});

test('a picture that never got out has no row, though the same question was asked before', () => {
  const lost: TranscriptItem = { kind: 'user', text: 'hi', unsent: true };
  expect(storedId(rows, [...items, lost], 6)).toBeUndefined();
  expect(storedId(rows, [...items, lost], 4)).toBe(5);
  expect(storedId(rows, [...items, lost], 0)).toBe(1);
});

test('hidden messages between two of yours do not hide the row', () => {
  const more = [...rows.slice(0, 5), { id: 7, role: 'user', text: 'said to him while he worked' }, ...rows.slice(5)];
  expect(storedId(more, items, 4)).toBe(5);
  expect(storedId(more, items, 2)).toBe(3);
});
