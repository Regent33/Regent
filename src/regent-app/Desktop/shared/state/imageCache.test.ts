import { beforeEach, describe, expect, test } from 'bun:test';
import { cacheImage, cachedImage, clearImageCache } from '@/shared/state/imageCache';

const uri = (data: string) => ({ uri: `data:${data}` });

describe('imageCache', () => {
  beforeEach(clearImageCache);

  test('round-trips a data URI within one session', () => {
    cacheImage('s1', 'shot.png', { uri: 'data:image/png;base64,AAA' });
    expect(cachedImage('s1', 'shot.png')).toEqual({ uri: 'data:image/png;base64,AAA' });
    expect(cachedImage('s1', 'other.png')).toBeUndefined();
  });

  test('keeps the size next to the URI, so a cache hit keeps its shape', () => {
    cacheImage('s1', 'wide.png', { uri: 'data:a', aspect: { width: 2100, height: 900 } });
    expect(cachedImage('s1', 'wide.png')?.aspect).toEqual({ width: 2100, height: 900 });
  });

  test('switching session drops the previous session bytes', () => {
    cacheImage('s1', 'shot.png', uri('a'));
    expect(cachedImage('s2', 'shot.png')).toBeUndefined();
    // …and going back does not resurrect them.
    expect(cachedImage('s1', 'shot.png')).toBeUndefined();
  });

  test('caps at 20 entries, evicting least recently used', () => {
    for (let i = 0; i < 20; i++) cacheImage('s1', `p${i}.png`, uri(`${i}`));
    // Touch the oldest so it is no longer the eviction candidate.
    expect(cachedImage('s1', 'p0.png')).toEqual(uri('0'));
    cacheImage('s1', 'p20.png', uri('20'));

    expect(cachedImage('s1', 'p0.png')).toEqual(uri('0'));
    expect(cachedImage('s1', 'p1.png')).toBeUndefined();
    expect(cachedImage('s1', 'p20.png')).toEqual(uri('20'));
  });
});
