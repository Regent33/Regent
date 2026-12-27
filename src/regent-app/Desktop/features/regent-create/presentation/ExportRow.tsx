'use client';
// One format in the Export menu: its name and what it is for, and live along
// the row what is happening to it. The row waits while its own export runs
// (a second click would start a second job), says why one failed, and offers
// the finished file in its folder.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CheckIcon, FolderIcon } from '@/shared/ui/icons';
import { type ExportJob, type FormatDef, fileName } from '@/features/regent-create/domain/exports';

export function ExportRow({
  format,
  job,
  busy,
  onStart,
  onReveal,
}: {
  format: FormatDef;
  /** The newest job of this format, if there is one. */
  job: ExportJob | undefined;
  busy: boolean;
  onStart: (format: FormatDef) => void;
  onReveal: (name: string) => void;
}) {
  const s = t().create;
  const label = s.formats[format.key];
  const percent = Math.round((job?.fraction ?? 0) * 100);
  const working = busy;
  const file = job?.state === 'done' ? job.paths[0] : undefined;
  return (
    <div className="flex flex-col">
      <div className="flex items-center gap-1">
        <button
          type="button"
          disabled={working}
          aria-busy={working || undefined}
          className="min-w-0 flex-1 cursor-pointer rounded-sm px-2.5 py-1.5 text-left transition-colors duration-100 enabled:hover:bg-hover disabled:cursor-default"
          onClick={() => onStart(format)}
        >
          <span className="block text-sm text-text-primary">{label}</span>
          <span className="block truncate text-xs text-text-tertiary">{s.formatHelp[format.key]}</span>
        </button>
        {working && (
          <span className="shrink-0 pr-2.5 text-xs tabular-nums text-text-secondary">
            {percent > 0 ? `${percent}%` : s.exportWorking}
          </span>
        )}
        {!working && file !== undefined && (
          <span className="flex shrink-0 items-center gap-0.5 pr-1">
            <CheckIcon className="size-3.5 text-accent" role="img" aria-hidden={false} aria-label={s.exportDone} />
            <Button variant="ghost" size="sm" onClick={() => onReveal(fileName(file))}>
              <FolderIcon className="size-3.5" />
              {s.show}
            </Button>
          </span>
        )}
      </div>
      {working && (
        <div
          role="progressbar"
          aria-label={label}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={percent > 0 ? percent : undefined}
          className="mx-2.5 mb-1.5 h-1 overflow-hidden rounded-full bg-track"
        >
          {/* A pulse covers setup until the first rendered frame arrives. */}
          <div
            className={`h-full rounded-full bg-accent transition-[width] duration-200 ${percent > 0 ? '' : 'w-full opacity-40 motion-safe:animate-pulse'}`}
            style={percent > 0 ? { width: `${percent}%` } : undefined}
          />
        </div>
      )}
      {!working && job?.state === 'failed' && (
        <p role="alert" className="px-2.5 pb-1.5 text-xs text-danger">
          {s.exportFailed}: {job.error}
        </p>
      )}
    </div>
  );
}
