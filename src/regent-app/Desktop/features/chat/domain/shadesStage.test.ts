import { expect, test } from 'bun:test';
import { nextStage, settle } from './shadesStage';

test('the shades dive when a conversation starts and stay gone through it', () => {
  expect(nextStage('here', false)).toBe('diving');
  expect(settle('diving')).toBe('gone');
  expect(nextStage('gone', false)).toBe('gone');
});

test('a new chat brings them back, even mid-dive', () => {
  expect(nextStage('gone', true)).toBe('rising');
  expect(nextStage('diving', true)).toBe('rising');
  expect(settle('rising')).toBe('here');
  expect(nextStage('here', true)).toBe('here');
});

test('a message sent while they are still climbing out sends them back down', () => {
  expect(nextStage('rising', false)).toBe('diving');
});
