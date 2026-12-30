'use client';
// Recursive workspace file tree. Unlike the Artifacts list (a flat slug→files
// map), this is arbitrary depth and lazy: a directory's children are fetched
// the first time it expands, then cached by the viewmodel.
import { memo } from 'react';
import type { Mark } from '@/features/workspace/domain/gitMarks';
import { GitMark, INK } from '@/features/workspace/presentation/GitMark';
import { ChevronDownIcon } from '@/shared/ui/icons';
import type { TreeEntry } from '@/features/workspace/domain/workspaceModel';

interface FileTreeProps {
  readonly levels: Record<string, readonly TreeEntry[]>;
  readonly expanded: ReadonlySet<string>;
  /** What git says of a file or a folder, by its path. */
  readonly marks?: ReadonlyMap<string, Mark>;
  readonly openPath?: string;
  /** Highlighted node — a folder counts, which is what makes "new file HERE"
   * work. Distinct from `openPath` (the file loaded in the editor). */
  readonly selectedPath?: string;
  readonly onToggle: (path: string) => void;
  readonly onOpen: (path: string) => void;
  readonly onSelect: (path: string, isDir: boolean) => void;
  /** Directory whose children to render; '' is the workspace root. */
  readonly dir?: string;
  readonly depth?: number;
}

export function FileTree({
  levels,
  expanded,
  marks,
  openPath,
  selectedPath,
  onToggle,
  onOpen,
  onSelect,
  dir = '',
  depth = 0,
}: FileTreeProps) {
  const entries = levels[dir];
  if (entries === undefined) return null;

  return (
    <ul>
      {entries.map((entry) => {
        const isOpenDir = entry.isDir && expanded.has(entry.path);
        // A folder can be selected too — that's what makes "new file here"
        // land where the user is pointing.
        const selected = entry.path === selectedPath || (!entry.isDir && entry.path === openPath);
        return (
          <li key={entry.path}>
            <Row {...{ entry, depth, isOpenDir, selected, onToggle, onOpen, onSelect }} mark={marks?.get(entry.path)} />
            {isOpenDir && (
              <FileTree
                levels={levels}
                expanded={expanded}
                marks={marks}
                openPath={openPath}
                selectedPath={selectedPath}
                onToggle={onToggle}
                onOpen={onOpen}
                onSelect={onSelect}
                dir={entry.path}
                depth={depth + 1}
              />
            )}
          </li>
        );
      })}
    </ul>
  );
}

interface RowProps extends Pick<FileTreeProps, 'onToggle' | 'onOpen' | 'onSelect'> {
  readonly entry: TreeEntry;
  readonly depth: number;
  readonly isOpenDir: boolean;
  readonly mark?: Mark;
  readonly selected: boolean;
}

/** Drawn again only for its own sake: a folder can hold thousands, and the
 * panel around them redraws with every letter you type into a file. */
const Row = memo(function Row({ entry, depth, isOpenDir, mark, selected, onToggle, onOpen, onSelect }: RowProps) {
  return (
    <button
      type="button"
      title={entry.path}
      data-tree-path={entry.path}
      aria-current={selected ? 'true' : undefined}
      // Indent by depth rather than nesting padding, so deep trees
      // don't lose horizontal room to stacked containers.
      style={{ paddingLeft: `${depth * 12 + 8}px` }}
      className={`far-off flex w-full cursor-pointer items-center gap-1 rounded-md py-1 pr-2 text-left text-[12.5px] [--about:19px] ${
        selected
          ? 'bg-sel text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-tertiary)]'
          : 'text-text-secondary hover:bg-hover hover:text-text-primary'
      }`}
      onClick={() => {
        onSelect(entry.path, entry.isDir);
        if (entry.isDir) onToggle(entry.path);
        else onOpen(entry.path);
      }}
    >
      {entry.isDir ? (
        <ChevronDownIcon className={`size-3 shrink-0 transition-transform ${isOpenDir ? '' : '-rotate-90'}`} />
      ) : (
        // Keeps file names aligned with directory labels.
        <span className="size-3 shrink-0" />
      )}
      <span className={`min-w-0 flex-1 truncate ${mark === undefined ? '' : INK[mark]}`}>{entry.name}</span>
      {mark !== undefined && <GitMark mark={mark} dot={entry.isDir} />}
    </button>
  );
});
