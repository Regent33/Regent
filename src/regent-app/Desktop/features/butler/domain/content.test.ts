// Pure-logic tests for what opens in the media card and what it keeps. Style of ../domain/presentation.test.ts.
import { describe, expect, test } from 'bun:test';
import { type ContentItem, classifyLinkCard, showItem, splitLinks } from './content';
import type { LinkCard } from './phase';

const image: LinkCard = { url: 'https://x.test/pic.png', title: 'Pic', host: 'x.test', isImage: true };
const video: LinkCard = {
  url: 'https://youtu.be/abc123ABCDE',
  title: 'Vid',
  host: 'youtu.be',
  youtubeId: 'abc123ABCDE',
  isImage: false,
};
const plain: LinkCard = { url: 'https://x.test/page', title: 'Page', host: 'x.test', isImage: false };

describe('classifyLinkCard', () => {
  test('promotes images and YouTube links; plain links stay null', () => {
    expect(classifyLinkCard(image)).toEqual({
      id: image.url,
      kind: 'image',
      url: image.url,
      title: 'Pic',
      host: 'x.test',
    });
    expect(classifyLinkCard(video)).toEqual({
      id: video.url,
      kind: 'video',
      url: video.url,
      title: 'Vid',
      host: 'youtu.be',
    });
    expect(classifyLinkCard(plain)).toBeNull();
  });
});

describe('splitLinks', () => {
  test('separates promoted items from the plain links Results keeps', () => {
    const { promoted, plain: kept } = splitLinks([image, video, plain]);
    // Only the FIRST promotable item opens a window (see MAX_AUTO_PROMOTED);
    // the rest are not lost, they fall back to the Results list.
    expect(promoted.map((p) => p.kind)).toEqual(['image']);
    expect(kept).toEqual([video, plain]);
  });

  test('a page of promotable results opens ONE window, not a wall of them', () => {
    // Live repro: "Home by Flo Rida" returned a page of video results, every
    // one promotable, and each opened its own floating window over the call.
    const results: LinkCard[] = Array.from({ length: 8 }, (_, i) => ({
      url: `https://youtu.be/vid${i}XXXXXXX`,
      title: `Result ${i}`,
      host: 'youtu.be',
      youtubeId: `vid${i}XXXXXXX`,
      isImage: false,
    }));
    const { promoted, plain: kept } = splitLinks(results);
    expect(promoted).toHaveLength(1);
    expect(kept).toHaveLength(7); // still reachable, just not thrown on screen
  });

  test('a links list with nothing promotable keeps everything in `plain`', () => {
    const { promoted, plain: kept } = splitLinks([plain]);
    expect(promoted).toEqual([]);
    expect(kept).toEqual([plain]);
  });
});

describe('showItem', () => {
  const [a, b] = [classifyLinkCard(image)!, classifyLinkCard(video)!];

  test('the newest is on show and the earlier ones are kept behind it', () => {
    expect(showItem(showItem([], a), b)).toEqual([a, b]);
  });

  test('showing one again brings it back instead of doubling it', () => {
    expect(showItem([a, b], a)).toEqual([b, a]);
    const same = [b, a];
    expect(showItem(same, a)).toBe(same);
  });

  test('keeps the last five', () => {
    const many = Array.from({ length: 8 }, (_, n) => ({ ...a, id: `${n}` }));
    expect(many.reduce(showItem, [] as readonly ContentItem[]).map((k) => k.id)).toEqual(['3', '4', '5', '6', '7']);
  });
});
