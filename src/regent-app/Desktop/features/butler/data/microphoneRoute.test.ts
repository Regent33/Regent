import { expect, test } from 'bun:test';
import { microphoneRoute } from './microphoneRoute';

test('a live request names its model, and goes to this computer like any other', () => {
  const origin = 'http://127.0.0.1:8000';
  const url = microphoneRoute(origin, 'gemini-live-1', 'private window', true);
  expect(url.origin + url.pathname).toBe(origin + '/call/live');
  expect(url.searchParams.get('model')).toBe('gemini-live-1');
  expect(url.searchParams.get('note')).toBe('private window');
  expect(url.searchParams.has('continues')).toBe(false);
  const standard = microphoneRoute(origin, null, 'private window', true);
  expect(standard.pathname).toBe('/call/turn');
  expect(standard.searchParams.get('note')).toBe('private window');
  expect(standard.searchParams.get('continues')).toBe('1');
});
