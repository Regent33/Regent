// How each kind of file is shown: by its ending, and by what the engine found
// in it (a text file without a known ending is still text).
import type { ArtifactKind } from '@/features/artifacts/viewmodels/useArtifactsList';

const ENDINGS = {
  pdf: 'pdf',
  word: 'docx docm dotx',
  sheet: 'xlsx xlsm xltx',
  slides: 'pptx pptm ppsx potx',
  video: 'mp4 webm mov m4v mkv ogv',
  sound: 'mp3 wav ogg oga opus m4a aac flac',
  markdown: 'md markdown',
  page: 'html htm',
  table: 'csv tsv',
  words: 'txt log text',
} as const;

/** `code` is every other text, `none` what can't be shown here. */
export type View = keyof typeof ENDINGS | 'picture' | 'code' | 'none';

export const ending = (name: string): string => (name.includes('.') ? name.slice(name.lastIndexOf('.') + 1).toLowerCase() : '');

export function viewOf(name: string, kind: ArtifactKind): View {
  const known = Object.entries(ENDINGS).find(([, ends]) => ends.split(' ').includes(ending(name)))?.[0] as View | undefined;
  return known ?? (kind === 'image' ? 'picture' : kind === 'text' ? 'code' : 'none');
}

/** Files whose words can be read as they are: they get "Preview | Raw". */
export const isText = (view: View, name: string): boolean =>
  ['markdown', 'page', 'table', 'words', 'code'].includes(view) || ending(name) === 'svg';

/** The engine sends texts up to this size; a longer one is shown raw, its first part. */
export const RAW_LIMIT = 2 * 1024 * 1024;

export function sizeText(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
