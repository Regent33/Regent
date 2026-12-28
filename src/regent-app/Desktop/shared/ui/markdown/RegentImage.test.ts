// A pasted or dropped image must show from the File the window already holds
// on the FIRST render of the just-sent message, and an attachment must never
// be asked of the deacon before it is staged (that was the error card: the
// file didn't exist yet).
//
// There's no DOM here, so effects never run; server-rendered markup is the
// first render. What the effect would do is `canFetch`, tested directly.
import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { withAttachmentIds } from '@/features/chat/data/attachmentNames';
import { cacheImage, clearImageCache } from '@/shared/state/imageCache';
import {
  forgetLocalPreview,
  localPreview,
  rememberLocalPreview,
  settleLocalPreviews,
} from '@/shared/state/localPreviews';
import { installFakeDecoder, png } from '@/shared/state/localPreviews.testkit';
import { canFetch, RegentImage } from '@/shared/ui/markdown/RegentImage';

let kit: ReturnType<typeof installFakeDecoder>;
beforeEach(() => {
  kit = installFakeDecoder();
  clearImageCache();
});
afterEach(() => kit.restore());

const NAME = '0b7c6f3e-1d2a-4c5b-9e8f-7a6b5c4d3e2f-image.png';
const render = (src: string, pending = false) =>
  renderToStaticMarkup(createElement(RegentImage, { src, alt: 'shot', pending }));

describe('RegentImage', () => {
  test("a picture from another site is not asked for: a card names the site", () => {
    const html = render('https://example.com/cat.png?d=what-you-said');
    expect(html).not.toContain('<img');
    expect(html).toContain('example.com');
    expect(html).toContain('<button');
    expect(render('https://upload.wikimedia.org/cat.png')).toContain('<img');
  });

  test('a remembered attachment renders its picture on the first render', async () => {
    await rememberLocalPreview(NAME, png(NAME));
    const html = render(NAME, true);
    expect(html).toContain('src="blob:test/0"');
    expect(html).toContain('width="1920"');
    expect(html).toContain('alt="shot"');
    expect(html).not.toContain('role="status"');
  });

  test('its staged path, in its own session, finds the same preview', async () => {
    await rememberLocalPreview(NAME, png(NAME));
    settleLocalPreviews([NAME], 'session-B');
    expect(render(`C:\\Users\\me\\.regent\\attachments\\session-B\\${NAME}`)).toContain('src="blob:test/0"');
  });

  test("another session's chip never shows this window's picture", async () => {
    await rememberLocalPreview(NAME, png(NAME, 'B bytes'));
    settleLocalPreviews([NAME], 'session-B');
    expect(render(`C:\\Users\\me\\.regent\\attachments\\session-A\\${NAME}`)).not.toContain('blob:test/0');
    expect(render(`C:\\work\\out\\${NAME}`)).not.toContain('blob:test/0');
    // A history chip that only kept a plain name has no id to match on.
    expect(render('image.png')).not.toContain('blob:test/0');
  });

  test('two messages each dropping image.png keep their own pictures', async () => {
    const [first] = withAttachmentIds([png('image.png', 'first')]);
    const [second] = withAttachmentIds([png('image.png', 'second')]);
    await rememberLocalPreview(first?.name ?? '', first as File);
    await rememberLocalPreview(second?.name ?? '', second as File);
    expect(render(first?.name ?? '')).toContain('src="blob:test/0"');
    expect(render(second?.name ?? '')).toContain('src="blob:test/1"');
  });

  test('an unstaged image the webview cannot decode waits calmly, never the error card', async () => {
    const tiff = new File(['II*'], 'scan.tiff', { type: 'image/tiff' });
    expect(await rememberLocalPreview('scan.tiff', tiff)).toBeUndefined();
    const html = render('scan.tiff', true);
    expect(html).toContain('role="status"');
    expect(html).not.toContain('could not be loaded');
  });

  test('canFetch: nothing goes to image.get before staging or while a preview shows', () => {
    const preview = { url: 'blob:x', width: 1, height: 1 };
    expect(canFetch(true, undefined, true)).toBe(false); // not staged yet
    expect(canFetch(true, preview, false)).toBe(false); // the window holds it
    expect(canFetch(false, undefined, false)).toBe(false); // https/data: render as-is
    expect(canFetch(true, undefined, false)).toBe(true); // staged, nothing local
  });

  test('an evicted, still-rendered picture keeps its shape on the next render', async () => {
    await rememberLocalPreview('p0.png', png('p0.png'));
    expect(render('p0.png')).toContain('width="1920"');
    forgetLocalPreview('p0.png');
    expect(localPreview('p0.png')).toBeUndefined();
    const html = render('p0.png');
    expect(html).not.toContain('h-40');
    expect(html).toContain('aspect-ratio:1920 / 1080');
  });

  test('a cached image.get picture keeps the size it came with', () => {
    cacheImage(undefined, 'chart.png', { uri: 'data:image/png;base64,AAA', aspect: { width: 800, height: 200 } });
    const html = render('chart.png');
    expect(html).toContain('src="data:image/png;base64,AAA"');
    expect(html).toContain('width="800"');
  });
});
