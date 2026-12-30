// A reader for the .zip archives of Windows releases: it trusts only the list
// at the end of the file, and one packed file is in memory at a time.
import { closeSync, fstatSync, openSync, readSync } from "node:fs";
import { inflateRawSync } from "node:zlib";
import type { Entry } from "./unpack.ts";

const END_SIZE = 22;
const MAX_LIST = 1024 * 1024;
const damaged = () => new Error("the archive is damaged");

export async function* zipEntries(path: string): AsyncGenerator<Entry> {
  const fd = openSync(path, "r");
  const slice = (offset: number, length: number): Buffer => {
    const part = Buffer.alloc(length);
    if (readSync(fd, part, 0, length, offset) !== length) throw damaged();
    return part;
  };
  try {
    const size = fstatSync(fd).size;
    const tail = slice(Math.max(0, size - END_SIZE - 0xffff), Math.min(size, END_SIZE + 0xffff));
    const end = tail.lastIndexOf(Buffer.from("PK\x05\x06", "latin1"));
    if (end < 0 || end + END_SIZE > tail.length) throw damaged();
    const count = tail.readUInt16LE(end + 10);
    const listed = tail.readUInt32LE(end + 12);
    // Also refuses the 64-bit variant, which marks its sizes as 0xffffffff.
    if (listed > MAX_LIST) throw damaged();
    const list = slice(tail.readUInt32LE(end + 16), listed);

    let at = 0;
    for (let i = 0; i < count; i++) {
      if (at + 46 > list.length || list.readUInt32LE(at) !== 0x02014b50) throw damaged();
      const method = list.readUInt16LE(at + 10);
      const packed = list.readUInt32LE(at + 20);
      const unpacked = list.readUInt32LE(at + 24);
      const nameEnd = at + 46 + list.readUInt16LE(at + 28);
      const mode = list.readUInt32LE(at + 38) >>> 16;
      const start = list.readUInt32LE(at + 42);
      const name = list.toString("utf8", at + 46, nameEnd);
      const link = (mode & 0o170000) === 0o120000;
      const encrypted = (list.readUInt16LE(at + 8) & 1) === 1;
      if (encrypted || (method !== 0 && method !== 8)) throw damaged();
      at = nameEnd + list.readUInt16LE(at + 30) + list.readUInt16LE(at + 32);

      const read = async () => {
        const head = slice(start, 30);
        if (head.readUInt32LE(0) !== 0x04034b50) throw damaged();
        const from = start + 30 + head.readUInt16LE(26) + head.readUInt16LE(28);
        const raw = slice(from, packed);
        const data = method === 0 ? raw : inflateRawSync(raw, { maxOutputLength: unpacked || 1 });
        if (data.length !== unpacked) throw damaged();
        return data;
      };
      yield {
        name,
        kind: link ? "link" : /[\\/]$/.test(name) ? "folder" : "file",
        size: unpacked,
        read,
      };
    }
  } finally {
    closeSync(fd);
  }
}
