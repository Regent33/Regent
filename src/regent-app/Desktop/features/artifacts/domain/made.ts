// Which of the files an answer made get a card under it.
import type { MadeFile } from '@/shared/kernel/transcript';
import { kindFor } from './things';

/** Documents, pictures and clips do. A script or a file of an unknown kind is
 * mostly how he got there: it gets one when the answer names it, or when there
 * is nothing else. A picture the answer already shows needs none. */
export function cardsFor(files: readonly MadeFile[], text: string): readonly MadeFile[] {
  const shown = (file: MadeFile) => text.split('](').slice(1).some((rest) => rest.split(')')[0]!.replaceAll('%20', ' ').endsWith(file.name));
  const left = files.filter((file) => !(kindFor(file.name).shelf === 'pictures' && shown(file)));
  // The most useful first; clips and sounds, which are as wide as the chat, come last.
  const place = ({ name }: MadeFile) => kindFor(name).rank + (kindFor(name).shelf === 'clips' ? 100 : 0);
  const byKind = (some: readonly MadeFile[]) => [...some].sort((a, b) => place(a) - place(b));
  const worth = left.filter((file) => {
    const { shelf } = kindFor(file.name);
    return (shelf !== undefined && shelf !== 'code') || text.includes(file.name);
  });
  // He shows a picture and says nothing of the script behind it: no card at all.
  return byKind(worth.length > 0 || left.length < files.length ? worth : left);
}
