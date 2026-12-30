// A reader for the .tar.gz archives of Linux and macOS releases. It goes
// through the file once, so only one packed file is in memory at a time.
import { createReadStream } from "node:fs";
import { createGunzip } from "node:zlib";
import type { Entry } from "./unpack.ts";

const BLOCK = 512;
const MAX_NOTE = 64 * 1024;

/** Takes exact byte counts out of a stream of chunks. */
class Bytes {
  #rest: Buffer = Buffer.alloc(0);
  readonly #chunks: AsyncIterator<Buffer>;

  constructor(source: AsyncIterable<Buffer>) {
    this.#chunks = source[Symbol.asyncIterator]();
  }

  async take(count: number): Promise<Buffer> {
    const parts: Buffer[] = [];
    let missing = count;
    while (missing > 0) {
      if (this.#rest.length === 0) {
        const next = await this.#chunks.next();
        if (next.done) throw new Error("the archive ends too early");
        this.#rest = next.value;
      }
      const part = this.#rest.subarray(0, missing);
      this.#rest = this.#rest.subarray(part.length);
      parts.push(part);
      missing -= part.length;
    }
    return Buffer.concat(parts, count);
  }
}

export async function* tarEntries(path: string): AsyncGenerator<Entry> {
  const file = createReadStream(path);
  const plain = createGunzip();
  file.on("error", (cause) => plain.destroy(cause));
  file.pipe(plain);
  const bytes = new Bytes(plain);
  try {
    for (;;) {
      const head = await bytes.take(BLOCK);
      if (head.every((b) => b === 0)) return;
      const text = (from: number, to: number) =>
        head.toString("utf8", from, to).replace(/\0.*$/s, "");
      const octal = (from: number, to: number) => Number.parseInt(text(from, to).trim(), 8);

      const sum = head.reduce((all, b, i) => all + (i >= 148 && i < 156 ? 32 : b), 0);
      const size = octal(124, 136);
      if (sum !== octal(148, 156) || !(size >= 0)) throw new Error("the archive is damaged");
      const type = text(156, 157);
      const prefix = text(257, 263) === "ustar" ? text(345, 500) : "";
      const name = prefix ? `${prefix}/${text(0, 100)}` : text(0, 100);

      let taken = false;
      const read = async () => {
        taken = true;
        const data = await bytes.take(size);
        await bytes.take((BLOCK - (size % BLOCK)) % BLOCK);
        return data;
      };
      if (type === "x" || type === "g") {
        // Extra notes (times, macOS attributes). One that renames or resizes
        // the next file would make this list untrue, so it is refused.
        if (size > MAX_NOTE || /(^|\n)\d+ (path|linkpath|size)=/.test(String(await read()))) {
          throw new Error("the archive renames its own files");
        }
        continue;
      }
      const kind = type === "0" || type === "" ? "file" : type === "5" ? "folder" : "link";
      yield { name, kind, size, read };
      if (!taken) await read();
    }
  } finally {
    file.destroy();
    plain.destroy();
  }
}
