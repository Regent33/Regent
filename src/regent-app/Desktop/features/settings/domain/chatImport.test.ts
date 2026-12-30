import { expect, test } from 'bun:test';
import { chatsThatFit, isFresh, toggled, toListing, toProjects, toReport } from './chatImport';

const row = (id: string, project: string | null, used_at: number, state = 'new') => ({
  id, title: `Title ${id}`, project, used_at, state,
});

test('an answer is read field by field, and a row that makes no sense is left out', () => {
  const listing = toListing({ chats: [row('a', '/work/site', 5), { id: 1 }, row('b', null, 6, 'odd'), null], undo: 3 });
  expect(listing.chats).toEqual([{ id: 'a', title: 'Title a', project: '/work/site', usedAt: 5000, state: 'new' }]);
  expect(listing.undo).toBe(3);
  expect(toListing(undefined)).toEqual({ chats: [], leftOut: [], undo: 0 });
  expect(toReport({ added: 2, skipped: [{ file: 'x.jsonl', why: 'too large' }] })).toEqual({
    added: 2, updated: 0, leftOut: [{ file: 'x.jsonl', why: 'too large' }],
  });
});

test('projects go by their folder, the one used last first', () => {
  const { chats } = toListing({ chats: [row('a', 'D:\\work\\site', 1), row('b', null, 2), row('c', 'D:\\work\\site', 9), row('d', '/home/x/api/', 5)] });
  const projects = toProjects(chats, 'No folder');
  expect(projects.map((p) => p.name)).toEqual(['site', 'api', 'No folder']);
  expect(projects[0].chats.map((c) => c.id)).toEqual(['c', 'a']);
});

test('a search looks at the title and the folder, a date at the last use', () => {
  const { chats } = toListing({ chats: [row('a', '/work/site', 1), row('b', '/work/api', 9)] });
  const ids = (query: string, since = 0) => chatsThatFit(chats, query, since).map((c) => c.id);
  expect(ids('')).toEqual(['a', 'b']);
  expect(ids(' SITE ')).toEqual(['a']);
  expect(ids('title b')).toEqual(['b']);
  expect(ids('', 5000)).toEqual(['b']);
});

test('ticking a group ticks the rest of it, and once more unticks it', () => {
  const some = toggled(new Set(['a', 'z']), ['a', 'b']);
  expect([...some].sort()).toEqual(['a', 'b', 'z']);
  expect([...toggled(some, ['a', 'b'])]).toEqual(['z']);
});

test('only what is new or has grown can be copied', () => {
  const { chats } = toListing({ chats: ['new', 'grown', 'copied', 'continued'].map((s) => row(s, null, 1, s)) });
  expect(chats.filter(isFresh).map((c) => c.id)).toEqual(['new', 'grown']);
});
