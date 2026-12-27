'use client';
// The header's Export, the page's one primary button. Its panel lists only
// what this kind can export, in groups; each row shows its own progress and
// waits while it runs. Under the groups, the files already made.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon, DownloadIcon } from '@/shared/ui/icons';
import { Popover } from '@/shared/ui/Popover';
import { formatBytes } from '@/features/regent-create/domain/bytes';
import { fileNameParts, groupedFormats } from '@/features/regent-create/domain/exports';
import type { ProjectDetail } from '@/features/regent-create/domain/project';
import type { ExportsApi } from '@/features/regent-create/viewmodels/useExports';
import { Banner } from './Banner';
import { ExportRow } from './ExportRow';

const FILES_SHOWN = 8;

/** Cut in the middle: the name's start gives way, its stamp and format stay. */
function FileName({ name }: { name: string }) {
  const [head, tail] = fileNameParts(name);
  return (
    <span className="flex min-w-0 flex-1 text-sm text-text-secondary" title={name}>
      <span className="min-w-0 truncate">{head}</span>
      <span className="shrink-0 whitespace-nowrap">{tail}</span>
    </span>
  );
}

export function ExportMenu({
  detail,
  exports,
  onReveal,
  defaultOpen,
}: {
  detail: ProjectDetail;
  exports: ExportsApi;
  onReveal: (name: string) => void;
  defaultOpen?: boolean;
}) {
  const s = t().create;
  const groups = groupedFormats(detail.kind);
  const working = groups.some((g) => g.formats.some((f) => exports.busy(f.id)));
  // The newest job of a format is the first, since jobs come newest first.
  const active = exports.jobs.find((job) => job.state === 'working');
  const jobOf = (id: string) => exports.jobs.find((j) => j.format === id);
  const lost = exports.jobs.find((j) => j.format === undefined && j.state === 'failed');
  return (
    <Popover
      label={s.exportTitle}
      width="w-80"
      // 10px from the 28px button to the 48px header's edge, then 8 past it.
      gap={18}
      defaultOpen={defaultOpen}
      trigger={(trigger) => (
        <Button size="sm" aria-busy={working || undefined} {...trigger}>
          {working
            ? <span aria-hidden className="size-3.5 rounded-full border-2 border-current border-r-transparent motion-safe:animate-spin" />
            : <DownloadIcon className="size-3.5" />}
          {working && active ? `${s.exportWorking} ${Math.floor(active.fraction * 100)}%` : s.exportTitle}
          <ChevronDownIcon className="size-3" />
        </Button>
      )}
    >
      <div className="flex max-h-[min(34rem,calc(100vh-8rem))] flex-col gap-1 overflow-y-auto p-2">
        {exports.startError !== undefined && <Banner className="mb-1">{exports.startError}</Banner>}
        {lost !== undefined && (
          <Banner className="mb-1">
            {s.exportOther}: {lost.error}
          </Banner>
        )}
        {groups.map((group) => (
          <section key={group.id} aria-label={s.groups[group.id]} className="flex flex-col">
            <h3 className="px-2.5 pb-0.5 pt-2 text-xs font-medium text-text-tertiary">{s.groups[group.id]}</h3>
            {group.formats.map((format) => (
              <ExportRow
                key={format.id}
                format={format}
                job={jobOf(format.id)}
                busy={exports.busy(format.id)}
                onStart={exports.start}
                onReveal={onReveal}
              />
            ))}
          </section>
        ))}
        <section aria-label={s.outputs} className="mt-2 flex flex-col border-t border-stroke-tertiary pt-2">
          <h3 className="px-2.5 pb-0.5 text-xs font-medium text-text-tertiary">{s.outputs}</h3>
          {detail.exports.length === 0 ? (
            <p className="px-2.5 py-1.5 text-xs text-text-tertiary">{s.noOutputs}</p>
          ) : (
            <ul className="flex flex-col">
              {detail.exports.slice(0, FILES_SHOWN).map((file) => (
                <li key={file.name} className="flex items-center gap-2 py-0.5 pl-2.5 pr-1">
                  <FileName name={file.name} />
                  <span className="shrink-0 text-xs tabular-nums text-text-tertiary">{formatBytes(file.bytes)}</span>
                  <Button
                    variant="ghost"
                    size="sm"
                    aria-label={`${s.show}: ${file.name}`}
                    onClick={() => onReveal(file.name)}
                  >
                    {s.showShort}
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </section>
      </div>
    </Popover>
  );
}
