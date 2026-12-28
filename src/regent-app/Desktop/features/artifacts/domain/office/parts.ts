// An Office file is a ZIP of XML parts that point at each other. What the
// readers of this folder need of one; data/officeFile.ts is the real thing.
import type { XmlNode } from './xml';

export interface Link {
  readonly target: string;
  /** The last word of its type: `image`, `chart`, `slideLayout`, `hyperlink`. */
  readonly type: string;
  /** Points out of the file. Never followed by itself. */
  readonly outside: boolean;
}

export interface Parts {
  /** A part as XML, or undefined when there is none. A long one is cut after its last whole `until`. */
  xml(path: string, until?: string): Promise<{ root: XmlNode; cut: boolean } | undefined>;
  /** What a part points at, by id, as paths in this file. */
  links(path: string): Promise<Readonly<Record<string, Link>>>;
  /** The address of a picture in the file, when it is a kind the App can draw. */
  picture(path: string): string | undefined;
}

/** `../media/image1.png`, seen from `ppt/slides/slide1.xml`, is `ppt/media/image1.png`. */
export function inside(from: string, target: string): string {
  const path = target.startsWith('/') ? [] : from.split('/').slice(0, -1);
  for (const step of target.split('/')) {
    if (step === '..') path.pop();
    else if (step !== '.' && step !== '') path.push(step);
  }
  return path.join('/');
}

/** The part of a kind that `path` points at. */
export const linked = async (parts: Parts, path: string, type: string): Promise<string | undefined> =>
  Object.values(await parts.links(path)).find((link) => link.type === type && !link.outside)?.target;
