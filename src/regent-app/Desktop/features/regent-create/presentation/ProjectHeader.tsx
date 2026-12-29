'use client';
// The project's header, 48px: the way back, its
// name, kind and size on the left; History and the one primary Export on the
// right. With no project yet it is the same bar, empty where the name will be.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ArrowLeftIcon } from '@/shared/ui/icons';
import type { ProjectDetail } from '@/features/regent-create/domain/project';
import type { ExportsApi } from '@/features/regent-create/viewmodels/useExports';
import { ExportMenu } from './ExportMenu';
import { HistoryMenu } from './HistoryMenu';

export type MenuId = 'export' | 'history' | 'size';

export interface ProjectHeaderProps {
  /** The project, or nothing while it opens or is being made. */
  readonly detail: ProjectDetail | undefined;
  /** A brand-new creation in progress, not an existing one opening. */
  readonly making: boolean;
  /** A turn is running: a creation being made cannot be left behind yet. */
  readonly busy: boolean;
  readonly exports: ExportsApi;
  readonly openMenu?: MenuId;
  readonly onBack: () => void;
  readonly onRestore: (version: number) => void;
  readonly onReveal: (name: string) => void;
}

export function ProjectHeader(p: ProjectHeaderProps) {
  const s = t().create;
  const d = p.detail;
  return (
    <header data-words className="flex h-12 shrink-0 items-center justify-between gap-4 px-4">
      <div className="flex min-w-0 items-center gap-3">
        {/* -ml: the glyph, not the button's padding, sits on the 16px gutter. */}
        <Button
          variant="ghost"
          size="iconSm"
          className="-ml-1.5"
          aria-label={s.back}
          title={s.back}
          disabled={p.making && p.busy}
          onClick={p.onBack}
        >
          <ArrowLeftIcon />
        </Button>
        {d !== undefined ? (
          <>
            <h1 className="min-w-0 truncate text-sm font-semibold text-text-primary" title={d.title}>
              {d.title}
            </h1>
            <span className="shrink-0 text-[13px] tabular-nums text-text-tertiary" title={s.kindHelp[d.kind]}>
              {s.kinds[d.kind]}, {s.meta(d.width, d.height, d.fps, d.durationS)}
            </span>
          </>
        ) : p.making ? (
          <h1 className="truncate text-sm font-semibold text-text-primary">{s.newCreation}</h1>
        ) : (
          <div aria-hidden className="h-4 w-40 rounded-sm bg-hover motion-safe:animate-pulse" />
        )}
      </div>
      {d !== undefined ? (
        <div className="flex shrink-0 items-center gap-2">
          <HistoryMenu detail={d} onRestore={p.onRestore} defaultOpen={p.openMenu === 'history'} />
          <ExportMenu detail={d} exports={p.exports} onReveal={p.onReveal} defaultOpen={p.openMenu === 'export'} />
        </div>
      ) : (
        !p.making && (
          // Where History and Export will be, so the bar does not change shape when they arrive.
          <div aria-hidden className="flex shrink-0 items-center gap-2">
            <div className="h-7 w-20 rounded-md bg-hover motion-safe:animate-pulse" />
            <div className="h-7 w-24 rounded-md bg-hover motion-safe:animate-pulse" />
          </div>
        )
      )}
    </header>
  );
}
