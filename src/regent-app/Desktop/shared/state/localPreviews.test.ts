import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import {
  forgetLocalPreview,
  localPreview,
  localSize,
  rememberLocalPreview,
  settleLocalPreviews,
  subscribeLocalPreviews,
} from '@/shared/state/localPreviews';
import { installFakeDecoder, png, sized, tiff } from '@/shared/state/localPreviews.testkit';

let kit: ReturnType<typeof installFakeDecoder>;
beforeEach(() => {
  kit = installFakeDecoder();
});
afterEach(() => kit.restore());

const MB = 1024 * 1024;

describe('localPreviews', () => {
  test('remember → lookup returns the blob URL and the decoded size', async () => {
    const preview = await rememberLocalPreview('shot.png', png('shot.png'));
    expect(preview).toEqual({ url: 'blob:test/0', width: 1920, height: 1080 });
    expect(localPreview('shot.png')).toEqual({ url: 'blob:test/0', width: 1920, height: 1080 });
    expect(localPreview('other.png')).toBeUndefined();
  });

  test('a non-image returns undefined without being decoded', async () => {
    const pdf = new File(['%PDF'], 'report.pdf', { type: 'application/pdf' });
    expect(await rememberLocalPreview('report.pdf', pdf)).toBeUndefined();
    expect(kit.decoded).toBe(0);
  });

  test('a dropped image with no MIME type still previews by its name', async () => {
    // The native drop reader builds `new File([bytes], name)` — type is ''.
    expect((await rememberLocalPreview('drop.png', new File(['png'], 'drop.png')))?.width).toBe(1920);
  });

  test('an image the webview cannot decode returns undefined and releases its URL', async () => {
    const tiff = new File(['II*'], 'scan.tiff', { type: 'image/tiff' });
    expect(await rememberLocalPreview('scan.tiff', tiff)).toBeUndefined();
    expect(localPreview('scan.tiff')).toBeUndefined();
    expect(kit.revoked).toEqual(['blob:test/0']);
  });

  test('a TIFF the webview cannot show still reserves its exact shape', async () => {
    const scan = new File([tiff({ little: true, width: 2480, height: 3508 })], 'scan.tiff', {
      type: 'image/tiff',
    });
    expect(await rememberLocalPreview('scan.tiff', scan)).toBeUndefined();
    expect(localSize('scan.tiff')).toEqual({ width: 2480, height: 3508 });
    // The staged path in its session finds the same shape.
    expect(localSize('/h/attachments/s1/scan.tiff')).toEqual({ width: 2480, height: 3508 });
  });

  test('the same File remembered twice decodes once and keeps its URL', async () => {
    const file = png('shot.png');
    const [first, second] = await Promise.all([
      rememberLocalPreview('shot.png', file),
      rememberLocalPreview('shot.png', file),
    ]);
    expect(kit.decoded).toBe(1);
    expect(second).toEqual(first);
    expect(kit.revoked).toEqual([]);
  });

  test('a 45-image draft keeps a preview for every chip at submit', async () => {
    const files = Array.from({ length: 45 }, (_, i) => png(`shot-${i}.png`));
    await Promise.all(files.map((f) => rememberLocalPreview(f.name, f))); // composer
    const atSubmit = await Promise.all(files.map((f) => rememberLocalPreview(f.name, f)));
    expect(files.filter((_, i) => atSubmit[i] === undefined).map((f) => f.name)).toEqual([]);
    expect(kit.decoded).toBe(45);
  });

  test('past 40 entries, the oldest SETTLED one goes and its URL is revoked', async () => {
    await rememberLocalPreview('draft.png', png('draft.png')); // stays pinned
    for (let i = 0; i < 40; i++) {
      await rememberLocalPreview(`p${i}.png`, png(`p${i}.png`));
      settleLocalPreviews([`p${i}.png`], 's1');
    }
    expect(localPreview('draft.png')?.url).toBe('blob:test/0');
    expect(localPreview('p0.png')).toBeUndefined();
    expect(kit.revoked).toEqual(['blob:test/1']);
  });

  test('a 200 MB byte budget evicts settled previews, never a draft', async () => {
    await rememberLocalPreview('old.png', sized('old.png', 150 * MB));
    settleLocalPreviews(['old.png'], 's1');
    await rememberLocalPreview('a.png', sized('a.png', 150 * MB));
    expect(localPreview('old.png')).toBeUndefined();
    await rememberLocalPreview('b.png', sized('b.png', 150 * MB));
    expect(localPreview('a.png')?.url).toBe('blob:test/1');
    expect(localPreview('b.png')?.url).toBe('blob:test/2');
  });

  test('removing a draft chip drops its preview and revokes its URL', async () => {
    await rememberLocalPreview('gone.png', png('gone.png'));
    forgetLocalPreview('gone.png');
    expect(localPreview('gone.png')).toBeUndefined();
    expect(kit.revoked).toEqual(['blob:test/0']);
  });

  test("a staged path matches only in the session it was staged into", async () => {
    await rememberLocalPreview('id-image.png', png('id-image.png'));
    // Before staging, only the bare name (the echo's chip) may match.
    expect(localPreview('/h/.regent/attachments/B/id-image.png')).toBeUndefined();
    settleLocalPreviews(['id-image.png'], 'B');
    expect(localPreview('/h/.regent/attachments/B/id-image.png')?.url).toBe('blob:test/0');
    expect(localPreview('C:\\Users\\me\\.regent\\attachments\\A\\id-image.png')).toBeUndefined();
    expect(localPreview('C:\\work\\out\\id-image.png')).toBeUndefined();
  });

  test('an evicted preview still knows its shape', async () => {
    await rememberLocalPreview('p0.png', png('p0.png'));
    forgetLocalPreview('p0.png');
    expect(localSize('p0.png')).toEqual({ width: 1920, height: 1080 });
  });

  test('subscribers hear when a decode lands', async () => {
    let heard = 0;
    const stop = subscribeLocalPreviews(() => heard++);
    await rememberLocalPreview('shot.png', png('shot.png'));
    stop();
    expect(heard).toBeGreaterThan(0);
  });
});
