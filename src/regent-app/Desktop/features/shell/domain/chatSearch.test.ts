import { expect, test } from 'bun:test';
import type { SessionRow } from '@/features/shell/domain/sessionList';
import { foundChats, partsOf, wordsToFind } from './chatSearch';

const chat = (id: string, title: string, lastActivityAt = '1'): SessionRow => ({ id, title, pinned: false, archived: false, lastActivityAt });
const chats = [chat('a', 'Kyoto trip', '1'), chat('b', 'Bread', '2'), chat('c', 'Trains', '3')];
const hits = new Map([['b', 'smells like >>>Kyoto<<<'], ['a', '>>>Kyoto<<< by train'], ['gone', '>>>Kyoto<<<']]);

test('chats with the name come first, then those where it was said, each once', () => {
  const found = foundChats(chats, 'kyoto', hits, 'chat', 8);
  expect(found.map((f) => f.session.id)).toEqual(['a', 'b']);
  expect(found[1].said).toEqual([{ text: 'smells like ', hit: false }, { text: 'Kyoto', hit: true }]);
  expect(found[0].said).toBeUndefined();
});

test('many names leave room for what was said', () => {
  const many = [...Array.from({ length: 20 }, (_, i) => chat(`n${i}`, `Kyoto ${i}`, String(i + 10))), chat('b', 'Bread')];
  const ids = foundChats(many, 'kyoto', new Map([['b', '>>>Kyoto<<<']]), 'chat', 8).map((f) => f.session.id);
  expect(ids).toHaveLength(8);
  expect(ids.at(-1)).toBe('b');
});

test('the opened chat is searched for what was typed, or for the word that was found', () => {
  expect(wordsToFind('train to', 'the >>>train<<< to Kyoto')).toBe('train to');
  expect(wordsToFind('kyoto train', 'the >>>train<<< to >>>Kyoto<<<')).toBe('train');
  expect(partsOf('plain')).toEqual([{ text: 'plain', hit: false }]);
});
