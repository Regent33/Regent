// The engine names what went wrong, the App says it. A name without words would
// come out in English.
import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { en } from '@/shared/i18n/en';
import { errorWords, waysOut } from './turnError';

const ENGINE = '../../crates/regent-deacon/src/application/dispatcher/prompt_ops/turn_errors.rs';

test('there are words for every name the engine has', () => {
  const names = [...readFileSync(ENGINE, 'utf8').matchAll(/(?:said|error)\(\s*"([a-z_]+)"/g)].map((m) => m[1]);
  expect(names.length).toBeGreaterThan(15);
  // `plan` comes with a sentence of its own.
  const without = names.filter((name) => !(name in en.turnError));
  expect(without).toEqual(['plan']);
});

test('it names whose key is missing, and an older engine is quoted', () => {
  expect(errorWords({ message: 'raw', why: 'no_key', about: 'Groq' })).toContain('no key for Groq');
  expect(errorWords({ message: 'as it was said' })).toBe('as it was said');
});

test('what helps is one click away', () => {
  expect(waysOut('no_key').map((way) => way.label)).toEqual(['Add a key', 'Choose another model']);
  expect(waysOut('plan_limit').map((way) => way.label)).toEqual(['Manage usage', 'Choose another model']);
  expect(waysOut('too_many')).toEqual([]);
});
