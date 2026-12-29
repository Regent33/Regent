import { expect, test } from 'bun:test';
import { referenceError, referencePrompt } from './references';

test('image pastes and video selections share one validated staging path', () => {
  const image = new File(['image'], 'clipboard.png', { type: 'image/png' });
  const video = new File(['movie'], 'clip.mp4', { type: 'video/mp4' });
  expect(referenceError([image, video])).toBeUndefined();
  expect(referenceError([new File(['no'], 'no.exe')])).toContain('Choose');
  expect(referenceError([{ ...video, size: 21 * 1024 ** 2, type: 'video/mp4' } as File])).toContain('20 MiB');
  expect(referenceError(Array(9).fill(image))).toContain('eight');
  expect(referencePrompt('/create a reel', [image, video])).toContain('project assets');
  expect(referencePrompt('no media', [])).toBe('no media');
});
