'use client';
// The explorer's half of a chat Ctrl+click. While the panel is on screen it
// publishes its root; a request for a file under that root walks the tree
// (the same levels it renders), expands the folders on the way and highlights
// the file. What the tree doesn't list (.git, a scoped-away folder) is
// revealed in the OS file manager instead, so a click never goes nowhere.
import { useEffect, useRef, useState } from 'react';
import { revealInFolder } from '@/shared/infrastructure/opener';
import { setSelectedFolder } from '@/shared/state/openFile';
import { openBeside, setExplorerRoot, useBeside, useRevealRequest } from '@/shared/state/pathLinks';
import type { TreeEntry } from '@/features/workspace/domain/workspaceModel';
import { walkToPath } from '@/features/workspace/domain/revealPath';

interface Tree {
  readonly reload: (dir: string) => Promise<readonly TreeEntry[] | undefined>;
  readonly expand: (paths: readonly string[]) => void;
}

/** `select` is the panel's own tree selection (the highlight); a revealed
 * folder is published as the selected folder, the same as a click on it. */
export function useExplorerReveal(
  root: string | undefined,
  tree: Tree,
  select: (selection: { path: string; isDir: boolean }) => void,
): void {
  useEffect(() => {
    setExplorerRoot(root);
    return () => setExplorerRoot(undefined);
  }, [root]);

  const request = useRevealRequest();
  // A request made before this panel mounted is not for it: replaying the
  // last click every time the panel reopens would be a ghost redirect.
  const seen = useRef(request?.seq);
  const [revealed, setRevealed] = useState<{ readonly path: string; readonly seq: number }>();

  useEffect(() => {
    if (request === undefined || request.seq === seen.current) return;
    seen.current = request.seq;
    let alive = true;
    void walkToPath(request.rel, tree.reload).then((found) => {
      if (!alive) return;
      if (found === undefined) return revealInFolder(request.path);
      const { path, isDir } = found.target;
      tree.expand(found.ancestors);
      select({ path, isDir });
      setSelectedFolder(isDir ? path : undefined);
      setRevealed({ path: found.target.path, seq: request.seq });
    });
    return () => {
      alive = false;
    };
    // Keyed on the request alone: a new tree or callback identity is not a new click.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [request]);

  // After the commit that expanded the folders, so the row exists to scroll to.
  useEffect(() => {
    if (revealed === undefined) return;
    document
      .querySelector(`[data-tree-path="${CSS.escape(revealed.path)}"]`)
      ?.scrollIntoView({ block: 'nearest' });
  }, [revealed]);
}

/** The panel's half of a chat Alt+click. The request waits for a panel that is
 * only now opening, and is taken once, so reopening the panel replays nothing. */
export function useOpenBeside(open: (path: string) => void): void {
  const path = useBeside();
  useEffect(() => {
    if (path === undefined) return;
    openBeside(undefined);
    open(path);
    // Keyed on the request alone: a new callback identity is not a new click.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [path]);
}
