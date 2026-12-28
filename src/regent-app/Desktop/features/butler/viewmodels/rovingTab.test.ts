import { expect, test } from 'bun:test';
import { tabStop } from './rovingTab';

test('the first preference present is the one Tab stop; the first item is the fallback (N5)', () => {
  const items = ['cam-a', 'cam-b', 'off'];
  expect(tabStop(items, 'cam-b', 'cam-a')).toBe('cam-b');
  expect(tabStop(items, undefined, 'cam-b')).toBe('cam-b');
  expect(tabStop(items, 'gone', undefined)).toBe('cam-a');
  expect(tabStop([], 'cam-a')).toBeUndefined();
});
