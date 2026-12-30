// Reads single files out of a ZIP in memory, with the browser's own unpacker.
// Nothing is unpacked before it is asked for, and never more than the limit.
export interface Zip {
  readonly names: readonly string[];
  /** A file of it, up to `limit` bytes; `cut` when there was more. */
  read(name: string, limit: number): Promise<{ bytes: Uint8Array<ArrayBuffer>; cut: boolean } | undefined>;
}

interface Entry {
  readonly packed: boolean;
  readonly size: number;
  readonly start: number;
}

const END = 0x06054b50;
const ENTRY = 0x02014b50;

/** The list of files stands at the end of a ZIP, in front of a last word that says where. */
export function openZip(data: Uint8Array<ArrayBuffer>): Zip {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  let end = data.length - 22;
  while (end >= 0 && end > data.length - 65_558 && view.getUint32(end, true) !== END) end--;
  if (end < 0 || view.getUint32(end, true) !== END) throw new Error('not a ZIP file');
  const entries = new Map<string, Entry>();
  let at = view.getUint32(end + 16, true);
  for (let left = view.getUint16(end + 10, true); left > 0 && at + 46 <= data.length && view.getUint32(at, true) === ENTRY; left--) {
    const [name, extra, comment] = [28, 30, 32].map((i) => view.getUint16(at + i, true)) as [number, number, number];
    entries.set(new TextDecoder().decode(data.subarray(at + 46, at + 46 + name)), {
      packed: view.getUint16(at + 10, true) !== 0,
      size: view.getUint32(at + 20, true),
      start: view.getUint32(at + 42, true),
    });
    at += 46 + name + extra + comment;
  }
  return {
    names: [...entries.keys()],
    async read(name, limit) {
      const entry = entries.get(name);
      if (entry === undefined) return undefined;
      const from = entry.start + 30 + view.getUint16(entry.start + 26, true) + view.getUint16(entry.start + 28, true);
      const body = data.subarray(from, from + entry.size);
      return entry.packed ? unpack(body, limit) : { bytes: body.subarray(0, limit), cut: body.length > limit };
    },
  };
}

async function unpack(body: Uint8Array<ArrayBuffer>, limit: number) {
  const reader = new Blob([body]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();
  const pieces: Uint8Array[] = [];
  let size = 0;
  while (size <= limit) {
    const { done, value } = await reader.read();
    if (done) break;
    pieces.push(value);
    size += value.length;
  }
  const cut = size > limit;
  if (cut) await reader.cancel();
  const bytes = new Uint8Array(Math.min(size, limit));
  let at = 0;
  for (const piece of pieces) {
    bytes.set(piece.subarray(0, bytes.length - at), at);
    at += piece.length;
    if (at >= bytes.length) break;
  }
  return { bytes, cut };
}
