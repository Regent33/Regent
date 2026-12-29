// What git says about each file, as the file list and the list of changes show
// it (owner, 2026-12-30: "I can't see which files are uncommitted").
import type { DiffFile } from '@/features/workspace/domain/parseDiff';
import type { GitEntry } from '@/features/workspace/domain/workspaceModel';

export type Mark = 'new' | 'changed' | 'deleted' | 'renamed' | 'conflict';

/** The letters other editors use. */
export const LETTER: Record<Mark, string> = { new: 'U', changed: 'M', deleted: 'D', renamed: 'R', conflict: '!' };

/** From git's two letters: the staged state, then the file's own. */
export function markOf(status: string): Mark {
  if (status.includes('U') || status === 'AA' || status === 'DD') return 'conflict';
  if (status === '??' || status.includes('A')) return 'new';
  if (status.includes('D')) return 'deleted';
  if (status.includes('R') || status.includes('C')) return 'renamed';
  return 'changed';
}

/** The marks by path in the file list. A folder has the one all its files share,
 * else "changed". `prefix`: git's paths start at the repo, the list's at the
 * folder that is open. */
export function treeMarks(entries: readonly GitEntry[], prefix: string): ReadonlyMap<string, Mark> {
  const marks = new Map<string, Mark>();
  for (const entry of entries) {
    if (!entry.path.startsWith(prefix)) continue;
    const parts = entry.path.slice(prefix.length).split('/');
    const mark = markOf(entry.status);
    marks.set(parts.join('/'), mark);
    for (let depth = parts.length - 1; depth > 0; depth--) {
      const folder = parts.slice(0, depth).join('/');
      const has = marks.get(folder);
      marks.set(folder, has === undefined || has === mark ? mark : 'changed');
    }
  }
  return marks;
}

export interface Change {
  /** As git has it, from the top of the repo. */
  readonly path: string;
  readonly mark: Mark;
  /** Missing while it loads. No lines: nothing that can be read. */
  readonly diff?: DiffFile;
}

/** One row for each file that counts as changed, so the list and the number
 * under it are the same ones. */
export function changesOf(entries: readonly GitEntry[], files: readonly DiffFile[] | undefined): readonly Change[] {
  const byPath = new Map(files?.map((file) => [file.path, file]));
  return entries.map(({ path, status }) => ({
    path,
    mark: markOf(status),
    ...(files === undefined ? {} : { diff: byPath.get(path) ?? { path, lines: [], adds: 0, dels: 0 } }),
  }));
}
