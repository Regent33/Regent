import { expect, test } from 'bun:test';
import { canCheck, checkLine } from './keyCheck';

test('what is left of a key, its own limit used up, and a bad key are three different things', () => {
  expect(checkLine({ state: 'works', limit: 5, left: 2.104 }).text).toBe('Works. $2.10 of its own $5.00 limit is left.');
  expect(checkLine({ state: 'works', limit: null, left: null })).toEqual({ text: 'Works. It has no limit of its own.', good: true });
  expect(checkLine({ state: 'used_up', limit: 5, left: 0 })).toEqual({
    text: 'Its own $5.00 limit is used up. Raise it at openrouter.ai/settings/keys.', good: false,
  });
  expect(checkLine({ state: 'refused' }).good).toBe(false);
  expect(canCheck('OPENROUTER_API_KEY_2')).toBe(true);
  expect(canCheck('GROQ_API_KEY')).toBe(false);
});
