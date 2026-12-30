import { expect, test } from 'bun:test';
import { personName } from './personName';

test('a name reads like a name', () => {
  expect(personName('aunt-emma')).toBe('Aunt Emma');
  expect(personName('Receipt-sorter')).toBe('Receipt Sorter');
  expect(personName('QA_team-')).toBe('QA Team');
  expect(personName('élodie')).toBe('Élodie');
});
