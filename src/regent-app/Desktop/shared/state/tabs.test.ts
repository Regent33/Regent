import { beforeEach, expect, test } from 'bun:test';

const kept = new Map<string, string>();
globalThis.localStorage = {
  getItem: (key: string) => kept.get(key) ?? null,
  setItem: (key: string, value: string) => void kept.set(key, value),
} as Storage;
const { chatHref, closeTab, goOnAs, lastChat, showTab } = await import('./tabs');
const open = () => JSON.parse(kept.get('regent.tabs') ?? '[]') as string[];

beforeEach(() => {
  for (const id of open()) closeTab(id);
});

test('a chat opens one tab and stays in its place', () => {
  for (const id of ['a', 'b', 'a']) showTab(id);
  expect(open()).toEqual(['a', 'b']);
});

test('closing a tab hands over to the chat beside it, and then to a new chat', () => {
  for (const id of ['a', 'b', 'c']) showTab(id);
  expect(closeTab('b')).toBe('c');
  expect(closeTab('c')).toBe('a');
  expect(closeTab('a')).toBeUndefined();
  expect(open()).toEqual([]);
});

test('the oldest tab makes room for a tenth', () => {
  for (let i = 0; i < 10; i++) showTab(`t${i}`);
  expect(open()).toHaveLength(9);
  expect(open()[0]).toBe('t1');
});

test('the way back leads to the last chat, or to a new one', () => {
  expect(lastChat()).toBe('/');
  showTab('one two');
  expect(lastChat()).toBe('/?id=one%20two');
  expect(chatHref()).toBe('/');
});

test('a chat that was shortened keeps its tab under its new number', () => {
  for (const id of ['a', 'b', 'c']) showTab(id);
  goOnAs('c', 'c2');
  goOnAs('a', 'a2');
  expect(open()).toEqual(['a2', 'b', 'c2']);
  expect(lastChat()).toBe('/?id=c2');
  goOnAs('b', 'c2');
  expect(open()).toEqual(['a2', 'c2']);
});
