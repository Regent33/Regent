import { expect, test } from 'bun:test';
import { deflateRawSync } from 'node:zlib';
import { openZip } from './zip';

/** A ZIP as programs write it: each file behind a short head, then the list of all. */
export function zipOf(files: Record<string, string>, packed = true): Uint8Array<ArrayBuffer> {
  const [bodies, list]: [Buffer[], Buffer[]] = [[], []];
  let at = 0;
  for (const [name, text] of Object.entries(files)) {
    const body = packed ? deflateRawSync(text) : Buffer.from(text);
    const head = Buffer.alloc(30);
    head.writeUInt32LE(0x04034b50, 0);
    head.writeUInt16LE(name.length, 26);
    const entry = Buffer.alloc(46);
    entry.writeUInt32LE(0x02014b50, 0);
    entry.writeUInt16LE(packed ? 8 : 0, 10);
    entry.writeUInt32LE(body.length, 20);
    entry.writeUInt16LE(name.length, 28);
    entry.writeUInt32LE(at, 42);
    bodies.push(head, Buffer.from(name), body);
    list.push(entry, Buffer.from(name));
    at += 30 + name.length + body.length;
  }
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(Object.keys(files).length, 10);
  end.writeUInt32LE(at, 16);
  return new Uint8Array(Buffer.concat([...bodies, ...list, end]));
}
const text = (read: { bytes: Uint8Array } | undefined) => read && new TextDecoder().decode(read.bytes);

test('files come out as they went in, packed or not', async () => {
  for (const packed of [true, false]) {
    const zip = openZip(zipOf({ 'a.txt': 'Ferry at nine', 'word/b.xml': '<b/>' }, packed));
    expect(zip.names).toEqual(['a.txt', 'word/b.xml']);
    expect(text(await zip.read('a.txt', 1000))).toBe('Ferry at nine');
    expect(text(await zip.read('word/b.xml', 1000))).toBe('<b/>');
    expect(await zip.read('gone', 1000)).toBeUndefined();
  }
});

test('a file that swells stops at the limit', async () => {
  const zip = openZip(zipOf({ bomb: 'a'.repeat(50_000_000) }));
  const { bytes, cut } = (await zip.read('bomb', 1000))!;
  expect([bytes.length, cut]).toEqual([1000, true]);
  expect((await openZip(zipOf({ s: 'abc' }, false)).read('s', 2))?.cut).toBe(true);
});

test('what is no ZIP is refused, and a damaged one ends', async () => {
  expect(() => openZip(new TextEncoder().encode('%PDF-1.7 no ZIP at all, and long enough'))).toThrow('not a ZIP');
  expect(() => openZip(new Uint8Array())).toThrow();
  const broken = zipOf({ 'a.txt': 'Ferry at nine' });
  broken.fill(0xff, 35, 48);
  expect(
    await openZip(broken)
      .read('a.txt', 1000)
      .then(
        () => 'read',
        () => 'refused',
      ),
  ).toBe('refused');
});
