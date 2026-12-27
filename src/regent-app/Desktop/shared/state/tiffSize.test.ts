import { describe, expect, test } from 'bun:test';
import { tiff } from './localPreviews.testkit';
import { tiffSize } from './tiffSize';

describe('tiffSize', () => {
  test('little-endian, SHORT values', async () => {
    expect(await tiffSize(tiff({ little: true, width: 640, height: 480 }))).toEqual({ width: 640, height: 480 });
  });

  test('big-endian, LONG values', async () => {
    expect(await tiffSize(tiff({ little: false, width: 70000, height: 9, long: true }))).toEqual({
      width: 70000,
      height: 9,
    });
  });

  test('an IFD far from the header (the usual layout of a big scan)', async () => {
    const blob = tiff({ little: true, width: 5000, height: 3000, at: 1_000_000 });
    expect(await tiffSize(blob)).toEqual({ width: 5000, height: 3000 });
  });

  test('anything else is undefined, never a throw', async () => {
    expect(await tiffSize(new Blob(['not a tiff at all']))).toBeUndefined();
    expect(await tiffSize(new Blob([]))).toBeUndefined();
    expect(await tiffSize(new Blob([new Uint8Array([0x49, 0x49, 42, 0, 0xff, 0xff, 0xff, 0x7f])]))).toBeUndefined();
  });
});
