// Made-up archives, a made-up installation and a local release server for the
// update tests. Everything lives in a temp folder; nothing here is shipped.
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { deflateRawSync, gzipSync } from "node:zlib";

export interface Item {
  readonly name: string;
  readonly data?: string | Buffer;
  /** Tar type letter; "2" is a symbolic link. Zip reads "2" as a link too. */
  readonly type?: string;
  /** What the header claims, when that is not the truth. */
  readonly claims?: number;
}

const made: string[] = [];
export function temp(): string {
  const dir = realpathSync.native(mkdtempSync(join(tmpdir(), "regent-update-")));
  made.push(dir);
  return dir;
}
/** Each test file calls this at its end: `afterAll(cleanUp)`. */
export function cleanUp(): void {
  for (const dir of made.splice(0)) {
    try {
      rmSync(dir, { recursive: true, force: true });
    } catch {} // still open somewhere; the system cleans its temp folder
  }
}

export const sha256 = (data: Buffer): string => createHash("sha256").update(data).digest("hex");

export function tarGz(items: readonly Item[]): Buffer {
  const blocks: Buffer[] = [];
  for (const { name, data = "", type = "0", claims } of items) {
    const body = Buffer.from(data);
    const head = Buffer.alloc(512);
    head.write(name, 0, 100, "utf8");
    head.write("0000755\0", 100);
    head.write(`${(claims ?? body.length).toString(8).padStart(11, "0")}\0`, 124);
    head.write(type, 156);
    if (type === "2") head.write("/etc/passwd", 157);
    head.write("ustar\0", 257);
    head.write("00", 263);
    head.fill(" ", 148, 156);
    const sum = head.reduce((a, b) => a + b, 0);
    head.write(`${sum.toString(8).padStart(6, "0")}\0 `, 148);
    blocks.push(head, body, Buffer.alloc((512 - (body.length % 512)) % 512));
  }
  return gzipSync(Buffer.concat([...blocks, Buffer.alloc(1024)]));
}

export function zip(items: readonly Item[]): Buffer {
  const files: Buffer[] = [];
  const list: Buffer[] = [];
  let offset = 0;
  for (const { name, data = "", type, claims } of items) {
    const label = Buffer.from(name);
    const body = Buffer.from(data);
    const packed = deflateRawSync(body);
    const facts = Buffer.alloc(26); // the part both headers share
    facts.writeUInt16LE(20, 0);
    facts.writeUInt16LE(8, 4);
    facts.writeUInt32LE(packed.length, 14);
    facts.writeUInt32LE(claims ?? body.length, 18);
    facts.writeUInt16LE(label.length, 22);
    const local = Buffer.concat([Buffer.from("PK\x03\x04", "latin1"), facts, label, packed]);
    const tail = Buffer.alloc(14);
    tail.writeUInt32LE(type === "2" ? 0xa1ff0000 : 0, 6);
    tail.writeUInt32LE(offset, 10);
    const madeBy = Buffer.from([20, 3]); // unix, so the link bit counts
    list.push(Buffer.concat([Buffer.from("PK\x01\x02", "latin1"), madeBy, facts, tail, label]));
    files.push(local);
    offset += local.length;
  }
  const listed = Buffer.concat(list);
  const end = Buffer.alloc(22);
  end.write("PK\x05\x06", 0, "latin1");
  end.writeUInt16LE(items.length, 8);
  end.writeUInt16LE(items.length, 10);
  end.writeUInt32LE(listed.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...files, listed, end]);
}

/** The two archive kinds a release ships, by the extension that picks the reader. */
export const KINDS = [
  { ext: "zip", pack: zip },
  { ext: "tar.gz", pack: tarGz },
] as const;

export function put(dir: string, name: string, data: string | Buffer): string {
  mkdirSync(dir, { recursive: true });
  const path = join(dir, name);
  writeFileSync(path, data);
  return path;
}
