// What Regent made, as things and not as files: a folder with a document or an
// web page in it is one thing, a folder of pictures is one thing for each picture.
import type { ArtifactFileRow, ArtifactGroup } from '@/features/artifacts/viewmodels/useArtifactsList';

export const SHELVES = ['documents', 'pictures', 'clips', 'code'] as const;
export type Shelf = (typeof SHELVES)[number];

/** Ending of the file: its shelf and what to call it. What a folder is about
 * comes first: slides matter more than the pictures lying beside them. */
const KINDS: readonly (readonly [Shelf, string, string])[] = [
  ['documents', 'PowerPoint', 'pptx ppt odp key'],
  ['documents', 'Word', 'docx doc odt rtf'],
  ['documents', 'Excel', 'xlsx xls ods'],
  ['documents', 'PDF', 'pdf'],
  ['clips', 'Clip', 'mp4 webm mov mkv'],
  ['clips', 'Sound', 'mp3 wav ogg flac m4a opus'],
  ['code', 'Web page', 'html htm'],
  ['documents', 'Table', 'csv tsv'],
  ['pictures', 'Picture', 'png jpg jpeg webp gif svg bmp avif'],
  ['documents', 'Text', 'md markdown txt'],
  ['code', 'Code', 'js jsx ts tsx py rs go css json sh ps1 yaml yml toml'],
];

const ending = (name: string) => name.slice(name.lastIndexOf('.') + 1).toLowerCase();
const kindOf = (name: string) => KINDS.findIndex(([, , ends]) => ends.split(' ').includes(ending(name)));

/** What a file is called and which shelf it lies on; nothing for an unknown ending. */
export function kindFor(name: string): { kind: string | undefined; shelf: Shelf | undefined; rank: number } {
  const at = kindOf(name);
  const [shelf, kind] = KINDS[at] ?? [];
  return { kind, shelf, rank: at < 0 ? KINDS.length : at };
}

export interface Thing {
  readonly id: string;
  readonly title: string;
  /** "PowerPoint", "Picture", or undefined for a file of no known kind. */
  readonly kind: string | undefined;
  readonly shelf: Shelf | undefined;
  readonly madeAt: number | undefined;
  /** What to open, and the picture to show for it. */
  readonly file: ArtifactFileRow;
  readonly cover: ArtifactFileRow | undefined;
  readonly group: ArtifactGroup;
}

/** `chat/corner-store-pitch.pptx` reads "Corner store pitch". */
export function plainTitle(path: string): string {
  const name = path.slice(path.lastIndexOf('/') + 1);
  const words = name.replace(/\.[a-z0-9]{1,8}$/i, '').replace(/[-_]+/g, ' ').trim();
  return words === '' ? name : words[0]!.toUpperCase() + words.slice(1);
}

/** The engine deletes a whole folder only at the top, and a loose file is no folder. */
export const canDeleteAll = ({ slug, files }: ArtifactGroup) => !slug.includes('/') && files[0]?.rel !== slug;

export function things(groups: readonly ArtifactGroup[]): Thing[] {
  return groups.flatMap((group) => {
    const make = (file: ArtifactFileRow, name: string, cover: ArtifactFileRow | undefined): Thing => {
      const [shelf, kind] = KINDS[kindOf(file.name)] ?? [];
      return { id: file.rel, title: plainTitle(name), kind, shelf, madeAt: group.createdAt, file, cover, group };
    };
    const pictures = group.files.filter((file) => file.kind === 'image');
    if (pictures.length > 0 && pictures.length === group.files.length) return pictures.map((file) => make(file, file.name, file));
    // An ending nobody knows (-1) comes last.
    const rank = (file: ArtifactFileRow) => (kindOf(file.name) + KINDS.length + 1) % (KINDS.length + 1);
    const [main] = [...group.files].sort((a, b) => rank(a) - rank(b));
    return main === undefined ? [] : [make(main, group.slug, pictures[0])];
  });
}

/** The things on a shelf (all of them without one; a set lies on each shelf it
 * has something for) that have every word looked for in their names. */
export function findThings(all: readonly Thing[], shelf: Shelf | undefined, query: string): Thing[] {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  return all.filter((thing) => {
    const alone = thing.file === thing.cover;
    const has = thing.shelf === shelf || (!alone && thing.group.files.some((file) => kindFor(file.name).shelf === shelf));
    if (shelf !== undefined && !has) return false;
    const text = [thing.title, thing.kind, thing.group.slug, ...(alone ? [thing.file.name] : thing.group.files.map((f) => f.name))]
      .join(' ')
      .toLowerCase();
    return words.every((word) => text.includes(word));
  });
}
