import { expect, test } from 'bun:test';
import { photoType } from './usePhotoPick';

test('a photo is known by its type, or by its name when it was dropped', () => {
  expect(photoType({ name: 'me.png', type: 'image/png' })).toBe('image/png');
  expect(photoType({ name: 'IMG_2041.JPG', type: '' })).toBe('image/jpeg');
  expect(photoType({ name: 'me.webp', type: '' })).toBe('image/webp');
});

test('what the engine cannot read is not a photo', () => {
  for (const file of [
    { name: 'a.heic', type: 'image/heic' },
    { name: 'a.svg', type: '' },
    { name: 'a.png', type: 'text/html' },
    { name: 'photo', type: '' },
    { name: 'notes.txt', type: '' },
  ]) {
    expect(photoType(file)).toBeUndefined();
  }
});
