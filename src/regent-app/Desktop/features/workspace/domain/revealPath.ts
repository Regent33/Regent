// The explorer's half of a chat Ctrl+click: walk the tree down to a
// workspace-relative path, one listed level at a time, so the panel can
// expand those folders and highlight the entry. I/O comes in as `list`, so the
// walk is tested without a deacon.
import type { TreeEntry } from '@/features/workspace/domain/workspaceModel';

export interface RevealTarget {
  readonly target: TreeEntry;
  /** Folders to expand, outermost first, in the tree's own spelling. */
  readonly ancestors: readonly string[];
}

/** `undefined` when the tree does not list it — a hidden folder (.git,
 * node_modules), a level scoped away, or a file gone — and the caller then
 * reveals it in the OS file manager instead. */
export async function walkToPath(
  rel: string,
  list: (dir: string) => Promise<readonly TreeEntry[] | undefined>,
): Promise<RevealTarget | undefined> {
  const segments = rel.split('/').filter((s) => s !== '');
  if (segments.length === 0) return undefined;
  const ancestors: string[] = [];
  let dir = '';
  for (const [i, segment] of segments.entries()) {
    const entries = (await list(dir)) ?? [];
    // Exact name first; Windows paths from the model may differ in case.
    const entry =
      entries.find((e) => e.name === segment) ??
      entries.find((e) => e.name.toLowerCase() === segment.toLowerCase());
    if (entry === undefined) return undefined;
    if (i === segments.length - 1) return { target: entry, ancestors };
    if (!entry.isDir) return undefined;
    ancestors.push(entry.path);
    dir = entry.path;
  }
  return undefined;
}
