'use client';
// One changed file: its name, its mark and how much came and went. It opens to
// show the lines.
import { t } from '@/shared/i18n/t';
import type { Change } from '@/features/workspace/domain/gitMarks';
import { GitMark } from '@/features/workspace/presentation/GitMark';
import { Button } from '@/shared/ui/Button';
import { CodeLines, languageOf } from '@/shared/ui/CodeLines';
import { ChevronRightIcon, PageIcon } from '@/shared/ui/iconsShell';
import { Loader } from '@/shared/ui/Loader';

/** More is slow to draw, and nobody reads it here. */
const MOST = 1500;

export function ChangeRow({ change, open, onToggle, onOpenFile }: {
  change: Change;
  open: boolean;
  onToggle: () => void;
  /** Missing for a file that can't be opened: deleted, or outside the folder. */
  onOpenFile?: () => void;
}) {
  const s = t().workspace;
  const { path, mark, diff } = change;
  const [folder, name] = [path.slice(0, path.lastIndexOf('/') + 1), path.slice(path.lastIndexOf('/') + 1)];
  return (
    <section className="border-b border-border-subtle last:border-b-0">
      <div className="sticky top-0 z-1 flex items-center gap-1 bg-(--solid-pane) pr-1.5 hover:bg-hover">
        <button type="button" aria-expanded={open} title={path} onClick={onToggle} className="flex min-w-0 flex-1 cursor-pointer items-center gap-2 py-1.5 pl-2 text-left">
          <ChevronRightIcon className={`size-3.5 shrink-0 text-text-tertiary transition-transform ${open ? 'rotate-90' : ''}`} />
          <GitMark mark={mark} />
          <span className="min-w-0 truncate text-xs text-text-primary">{name}</span>
          {/* From its end: what is nearest to the file says the most. */}
          <span dir="rtl" className="min-w-0 flex-1 truncate text-left text-[11px] text-text-tertiary"><bdi>{folder}</bdi></span>
          {diff !== undefined && diff.adds > 0 && <span className="shrink-0 font-mono text-[11px] text-accent-hover">+{diff.adds}</span>}
          {diff !== undefined && diff.dels > 0 && <span className="shrink-0 font-mono text-[11px] text-danger">−{diff.dels}</span>}
        </button>
        {onOpenFile !== undefined && (
          <Button size="iconSm" variant="ghost" aria-label={`${s.openInEditor}: ${name}`} title={s.openInEditor} onClick={onOpenFile}>
            <PageIcon className="size-3.5" />
          </Button>
        )}
      </div>
      {open && diff === undefined && <div className="flex justify-center py-3"><Loader /></div>}
      {open && diff?.lines.length === 0 && <p className="px-3 pt-1 pb-2.5 text-xs text-text-tertiary">{s.notShown}</p>}
      {open && diff !== undefined && diff.lines.length > 0 && (
        <div className="overflow-x-auto pb-2">
          <CodeLines lines={diff.lines.length > MOST ? diff.lines.slice(0, MOST) : diff.lines} language={languageOf(path)} />
          {diff.lines.length > MOST && <p className="px-3 pt-1.5 text-xs text-text-tertiary">{s.moreLines(diff.lines.length - MOST)}</p>}
        </div>
      )}
    </section>
  );
}
