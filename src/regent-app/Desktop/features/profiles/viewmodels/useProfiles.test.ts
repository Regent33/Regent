import { expect, test } from 'bun:test';
import { nextList, readList } from './useProfiles';

const now = { profiles: ['default', 'work'], active: 'work', turn: 3 };

test('a read that brings nothing new changes nothing', () => {
  expect(nextList(now, { profiles: ['default', 'work'], active: 'work' })).toBe(now);
});

test('somebody else in use is a new turn; a new name for the same one is not', () => {
  expect(nextList(now, { profiles: ['default', 'work'], active: 'default' }).turn).toBe(4);
  expect(nextList(now, { profiles: ['default', 'office'], active: 'office' }, 'office')).toEqual({
    profiles: ['default', 'office'],
    active: 'office',
    turn: 3,
  });
  // One that isn't in use came or went: the texts on the page stay.
  expect(nextList(now, { profiles: ['default', 'home', 'work'], active: 'work' }).turn).toBe(3);
  // Deleted while in use: the main one takes over.
  expect(nextList(now, { profiles: ['default'], active: 'default' }, 'office').turn).toBe(4);
});

test('only a whole list is read', () => {
  expect(readList({ profiles: ['default', 3], active: 'default' })).toEqual({ profiles: ['default'], active: 'default' });
  for (const bad of [null, 'x', {}, { profiles: ['a'] }, { active: 'a' }]) expect(readList(bad)).toBeUndefined();
});
