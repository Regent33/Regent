// A Word, Excel or PowerPoint file from the artifacts folder, opened in memory.
import { type Link, type Parts, inside } from '../domain/office/parts';
import { parseXml } from '../domain/office/xml';
import { readStart } from './artifactFile';
import { type Zip, openZip } from './zip';

export const OFFICE_LIMIT = 80 * 1024 * 1024;
/** Unpacked, for one part. A big sheet shows its first rows, anything else is refused. */
const XML_LIMIT = 24 * 1024 * 1024;
const SHEET_LIMIT = 6 * 1024 * 1024;
/** For all pictures of a file together. */
const PICTURE_LIMIT = 256 * 1024 * 1024;
const PICTURES: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  bmp: 'image/bmp',
  webp: 'image/webp',
  svg: 'image/svg+xml',
  avif: 'image/avif',
};

export class TooBig extends Error {
  override readonly name = 'TooBig';
}

export interface OfficeFile extends Parts {
  /** Lets go of the pictures. */
  close(): void;
}

/** Opens the file, reads it, and keeps its pictures until `close`. */
export async function readOffice<T>(rel: string, read: (file: Parts) => Promise<T>): Promise<{ value: T; close: () => void }> {
  const file = await openOffice(rel);
  try {
    return { value: await read(file), close: file.close };
  } catch (cause) {
    file.close();
    throw cause;
  }
}

async function openOffice(rel: string): Promise<OfficeFile> {
  const { bytes, total } = await readStart(rel, OFFICE_LIMIT);
  if (total > OFFICE_LIMIT) throw new TooBig();
  const zip = openZip(bytes);
  return officeParts(zip, await pictures(zip));
}

/** The pictures are unpacked up front, so a page can be drawn in one go. */
async function pictures(zip: Zip): Promise<Map<string, string>> {
  const found = new Map<string, string>();
  let room = PICTURE_LIMIT;
  for (const name of zip.names) {
    const type = PICTURES[name.slice(name.lastIndexOf('.') + 1).toLowerCase()];
    if (type === undefined || !name.includes('/media/')) continue;
    const file = await zip.read(name, room);
    if (file === undefined || file.cut) continue;
    room -= file.bytes.length;
    found.set(name, URL.createObjectURL(new Blob([file.bytes], { type })));
  }
  return found;
}

export function officeParts(zip: Zip, images: ReadonlyMap<string, string>): OfficeFile {
  const xml: Parts['xml'] = async (path, until) => {
    const part = await zip.read(path, until === undefined ? XML_LIMIT : SHEET_LIMIT);
    if (part === undefined) return undefined;
    if (part.cut && until === undefined) throw new TooBig();
    const text = new TextDecoder().decode(part.bytes);
    return { root: parseXml(part.cut ? text.slice(0, text.lastIndexOf(until!) + until!.length) : text), cut: part.cut };
  };
  const known = new Map<string, Promise<Readonly<Record<string, Link>>>>();
  const read = async (path: string) => {
    const slash = path.lastIndexOf('/') + 1;
    const rels = await xml(`${path.slice(0, slash)}_rels/${path.slice(slash)}.rels`);
    return Object.fromEntries(
      (rels?.root.kids[0]?.kids ?? []).map(({ attrs }): [string, Link] => {
        const outside = attrs.TargetMode === 'External';
        const target = attrs.Target ?? '';
        return [attrs.Id ?? '', { target: outside ? target : inside(path, target), type: (attrs.Type ?? '').split('/').pop()!, outside }];
      }),
    );
  };
  return {
    xml,
    links: (path) => {
      const links = known.get(path) ?? read(path);
      known.set(path, links);
      return links;
    },
    picture: (path) => images.get(path),
    close: () => images.forEach((url) => URL.revokeObjectURL(url)),
  };
}
