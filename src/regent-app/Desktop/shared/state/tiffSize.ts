// A TIFF's width and height, read from its first IFD (tags 256 and 257), so a
// picture the webview cannot decode still reserves its exact box in the message
// (no jump when the deacon's preview arrives). Reads only the header and the
// directory, never the pixels. Classic TIFF only; undefined for anything else.
const WIDTH = 256;
const HEIGHT = 257;
const SHORT = 3;
const LONG = 4;
const MAX_ENTRIES = 4096;

export interface TiffSize {
  readonly width: number;
  readonly height: number;
}

const view = async (file: Blob, from: number, to: number) =>
  new DataView(await file.slice(from, to).arrayBuffer());

export async function tiffSize(file: Blob): Promise<TiffSize | undefined> {
  try {
    const head = await view(file, 0, 8);
    if (head.byteLength < 8) return undefined;
    const mark = head.getUint16(0);
    const little = mark === 0x4949;
    if (!little && mark !== 0x4d4d) return undefined;
    if (head.getUint16(2, little) !== 42) return undefined;
    const ifd = head.getUint32(4, little);
    const count = (await view(file, ifd, ifd + 2)).getUint16(0, little);
    if (count === 0 || count > MAX_ENTRIES) return undefined;
    const rows = await view(file, ifd + 2, ifd + 2 + count * 12);
    let width: number | undefined;
    let height: number | undefined;
    for (let at = 0; at + 12 <= rows.byteLength; at += 12) {
      const tag = rows.getUint16(at, little);
      if (tag !== WIDTH && tag !== HEIGHT) continue;
      const type = rows.getUint16(at + 2, little);
      const value =
        type === SHORT ? rows.getUint16(at + 8, little) : type === LONG ? rows.getUint32(at + 8, little) : 0;
      if (tag === WIDTH) width = value;
      else height = value;
    }
    return width !== undefined && height !== undefined && width > 0 && height > 0
      ? { width, height }
      : undefined;
  } catch {
    return undefined;
  }
}
