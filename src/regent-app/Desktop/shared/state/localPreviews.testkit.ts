// Test-only. Bun has no image decoder and no blob store, so this stands in
// both for localPreviews' tests: `URL.createObjectURL` numbers its URLs
// (`blob:test/0`, `blob:test/1`, …), `new Image()` + `decode()` reports
// 1920×1080 (TIFF and any file named `broken…` reject, like Chromium on a
// format it can't show), and every revoke is recorded. `stall` makes decodes
// hang. `restore()` puts the real globals back.
import { clearLocalPreviews } from '@/shared/state/localPreviews';

export function installFakeDecoder() {
  const realCreate = URL.createObjectURL;
  const realRevoke = URL.revokeObjectURL;
  const realImage = (globalThis as { Image?: unknown }).Image;
  const blobs = new Map<string, Blob>();
  const kit = {
    created: 0,
    decoded: 0,
    revoked: [] as string[],
    stall: false,
    restore() {
      clearLocalPreviews();
      URL.createObjectURL = realCreate;
      URL.revokeObjectURL = realRevoke;
      Object.assign(globalThis, { Image: realImage });
    },
  };
  URL.createObjectURL = (blob: Blob | MediaSource) => {
    const url = `blob:test/${kit.created++}`;
    if (blob instanceof Blob) blobs.set(url, blob);
    return url;
  };
  URL.revokeObjectURL = (url: string) => {
    kit.revoked.push(url);
  };
  class FakeImage {
    src = '';
    naturalWidth = 0;
    naturalHeight = 0;
    async decode(): Promise<void> {
      kit.decoded++;
      if (kit.stall) await new Promise(() => {});
      const blob = blobs.get(this.src);
      const name = blob instanceof File ? blob.name : '';
      if (blob === undefined || blob.type === 'image/tiff' || name.startsWith('broken')) {
        throw new Error('EncodingError: The source image cannot be decoded.');
      }
      this.naturalWidth = 1920;
      this.naturalHeight = 1080;
    }
  }
  Object.assign(globalThis, { Image: FakeImage });
  return kit;
}

export const png = (name: string, body = 'png bytes') => new File([body], name, { type: 'image/png' });

/** A File that claims `bytes` without holding them — for the byte budget. */
export function sized(name: string, bytes: number): File {
  const file = png(name);
  Object.defineProperty(file, 'size', { value: bytes });
  return file;
}

/** A TIFF with one IFD holding ImageWidth (256) and ImageLength (257), at `at`. */
export function tiff(opts: { little: boolean; width: number; height: number; long?: boolean; at?: number }): Blob {
  const { little, width, height, long = false, at = 8 } = opts;
  const buf = new DataView(new ArrayBuffer(at + 2 + 2 * 12 + 4));
  buf.setUint16(0, little ? 0x4949 : 0x4d4d);
  buf.setUint16(2, 42, little);
  buf.setUint32(4, at, little);
  buf.setUint16(at, 2, little);
  const put = (i: number, tag: number, value: number) => {
    const o = at + 2 + i * 12;
    buf.setUint16(o, tag, little);
    buf.setUint16(o + 2, long ? 4 : 3, little);
    buf.setUint32(o + 4, 1, little);
    if (long) buf.setUint32(o + 8, value, little);
    else buf.setUint16(o + 8, value, little);
  };
  put(0, 256, width);
  put(1, 257, height);
  return new Blob([buf.buffer]);
}
