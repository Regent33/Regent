import { expect, test } from 'bun:test';
import { chatGroups, chatMatches, type SessionRow, sessionLabel, shortAge, switcherList, usedAt } from './sessionList';

const chat = (id: string, minute: number, extra: Partial<SessionRow> = {}): SessionRow => ({
  id: `sess_${id}`,
  title: `Chat ${id}`,
  pinned: false,
  archived: false,
  lastActivityAt: `2026-12-23T10:${String(minute).padStart(2, '0')}:00Z`,
  ...extra,
});
const ids = (rows: readonly SessionRow[]) => rows.map((row) => row.id.replace('sess_', '')).join(' ');

test('chats opened in this window come first, latest first; the rest by their last message', () => {
  const chats = [chat('a', 1), chat('b', 9), chat('c', 5), chat('d', 7)];
  expect(ids(switcherList(chats, [], ''))).toBe('b d c a');
  // Reading an old chat makes it the one Ctrl+Tab goes back to.
  expect(ids(switcherList(chats, ['sess_c', 'sess_a'], ''))).toBe('c a b d');
});

test('archived chats and deleted ones stay out', () => {
  const chats = [chat('a', 1), chat('b', 2, { archived: true })];
  expect(ids(switcherList(chats, ['sess_gone', 'sess_b'], ''))).toBe('a');
});

test('typing filters every chat by its name, not only the ones shown', () => {
  const chats = Array.from({ length: 30 }, (_, i) => chat(`n${i}`, i));
  expect(switcherList(chats, [], '')).toHaveLength(8);
  expect(ids(switcherList([...chats, chat('old', 0, { title: 'Trip to Kyoto' })], [], ' kyoto'))).toBe('old');
});

test('a chat without a name shows where it came from', () => {
  expect(sessionLabel({ id: 'sess_3f9c2a11', source: 'telegram' }, 'session')).toBe('telegram · 3f9c2a');
  expect(sessionLabel({ id: 'sess_3f9c2a11' }, 'session')).toBe('session · 3f9c2a');
  expect(sessionLabel({ id: 'sess_3f9c2a11', source: 'deacon' }, 'Chat')).toBe('Chat · 3f9c2a');
});

test('a chat is as old as its last message, in seconds or in words', () => {
  const at = Date.UTC(2026, 11, 23, 10, 0, 0);
  expect(usedAt(chat('a', 0))).toBe(at);
  expect(usedAt(chat('a', 0, { lastActivityAt: String(at / 1000) }))).toBe(at);
  expect(usedAt(chat('a', 0, { lastActivityAt: undefined, startedAt: String(at) }))).toBe(at);
  expect(usedAt(chat('a', 0, { lastActivityAt: 'soon' }))).toBeUndefined();
  const minute = 60_000;
  expect([0, 9, 59, 200, 1440 * 12].map((age) => shortAge(at, at + age * minute))).toEqual(['now', '9m', '59m', '3h', '12d']);
  expect(shortAge(undefined, at)).toBe('');
});

test('the panel keeps pinned, today, earlier and archived chats apart', () => {
  const now = new Date(2026, 11, 23, 15, 0, 0).getTime();
  const on = (day: number, hour: number) => ({ lastActivityAt: new Date(2026, 11, day, hour).toISOString() });
  const groups = chatGroups([
    chat('late', 0, on(22, 23)),
    chat('early', 0, on(23, 1)),
    chat('noon', 0, on(23, 12)),
    chat('pin', 0, { ...on(20, 9), pinned: true }),
    chat('old', 0, { ...on(23, 14), pinned: true, archived: true }),
  ], now);
  expect(ids(groups.pinned)).toBe('pin');
  expect(ids(groups.today)).toBe('noon early');
  expect(ids(groups.earlier)).toBe('late');
  expect(ids(groups.archived)).toBe('old');
});

test('the panel finds a chat by name, model or where it came from', () => {
  const trip = chat('a', 0, { title: 'Trip to Kyoto', model: 'glm-5.3-flash', source: 'telegram' });
  for (const words of ['kyoto ', 'GLM', 'telegram', '']) expect(chatMatches(trip, words, 'chat')).toBe(true);
  expect(chatMatches(trip, 'osaka', 'chat')).toBe(false);
});
