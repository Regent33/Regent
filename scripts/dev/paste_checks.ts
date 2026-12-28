// The pass/fail rules of paste_fixtures.ts, apart from the CDP plumbing so they
// can be tested without the app (bun test scripts/dev).
import type { Pasted, Sent } from './paste_probe';

export interface Fixture {
  readonly name: string;
  readonly mime: string;
}

/** `actual` is within 1% of `expected`. */
export const within = (actual: number | undefined, expected: number): boolean =>
  actual !== undefined && Math.abs(actual / expected - 1) <= 0.01;

/** Formats the webview cannot decode: the composer shows a name chip. */
export const cannotDecode = (f: Fixture): boolean => /tiff?$/i.test(f.name) || f.mime === 'image/tiff';

/** The tallest a picture stands in the user's own bubble (px). */
export const BUBBLE_MAX_PX = 320;

/** The composer: a thumbnail at the real shape (cropped only past 3:4 / 4:1),
 * or, for a format the webview cannot show, a name chip with "No preview". */
export function composerOk(f: Fixture, ratio: number, pasted: Pasted): boolean {
  if (cannotDecode(f)) return pasted.kind === 'name-chip' && pasted.noPreview === true;
  return pasted.kind === 'thumb' && within(pasted.ratio, Math.min(4, Math.max(0.75, ratio)));
}

/** The sent message: the box reserved before any pixel (the first <img>, and
 * the placeholder when it was seen) is the box the picture ends in, it has the
 * picture's shape unless cropped at the bubble's height cap, and `image.get`
 * ran only when the webview could not decode it. */
export function messageOk(f: Fixture, ratio: number, sent: Sent | undefined): boolean {
  if (sent === undefined) return true;
  if (sent.kind !== 'picture') return false;
  const allowedGets = cannotDecode(f) ? 1 : 0;
  const stable = within(sent.reserved, sent.loaded ?? Number.NaN) &&
    (sent.placeholder === undefined || within(sent.placeholder, sent.loaded ?? Number.NaN));
  const shaped = within(sent.reserved, ratio) || (sent.height ?? Infinity) <= BUBBLE_MAX_PX + 1;
  return stable && shaped && sent.imageGets <= allowedGets;
}
