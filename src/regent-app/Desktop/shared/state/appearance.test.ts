import { expect, test } from 'bun:test';
import { readAppearance } from './appearance';

const DEFAULTS = { glass: true, picture: 'glasses', foldOnCalls: true, call: 'face', newChats: false, dots: 'lively' } as const;

test('a first start has the defaults', () => {
  expect(readAppearance(null)).toEqual(DEFAULTS);
});

test('saved choices come back, and only choices that exist', () => {
  expect(readAppearance('{"glass":false,"call":"voice","newChats":true,"dots":"wild","extra":1}')).toEqual({
    ...DEFAULTS,
    glass: false,
    call: 'voice',
    newChats: true,
  });
});

test('a broken save does not break the look', () => {
  expect(readAppearance('{"glass":')).toEqual(DEFAULTS);
  expect(readAppearance('null')).toEqual(DEFAULTS);
});
