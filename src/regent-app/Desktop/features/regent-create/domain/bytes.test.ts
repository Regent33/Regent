import { expect, test } from 'bun:test';
import { formatBytes } from './bytes';

test('a size reads in plain units', () => {
  expect(formatBytes(812)).toBe('812 B');
  expect(formatBytes(3482)).toBe('3.4 KB');
  expect(formatBytes(12 * 1024 * 1024)).toBe('12 MB');
  expect(formatBytes(5 * 1024 ** 3)).toBe('5.0 GB');
  expect(formatBytes(-1)).toBe('');
  expect(formatBytes(Number.NaN)).toBe('');
});
