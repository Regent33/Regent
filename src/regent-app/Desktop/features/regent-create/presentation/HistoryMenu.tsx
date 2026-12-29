'use client';
// The header's History: every saved version of the project, each with Restore.
// Restoring keeps the version it replaces, and the panel says so.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { HistoryIcon } from '@/shared/ui/icons';
import { Popover } from '@/shared/ui/Popover';
import type { ProjectDetail } from '@/features/regent-create/domain/project';

export function HistoryMenu({
  detail,
  onRestore,
  defaultOpen,
}: {
  detail: ProjectDetail;
  onRestore: (version: number) => void;
  defaultOpen?: boolean;
}) {
  const s = t().create;
  return (
    <Popover
      label={s.versions}
      width="w-72"
      // 10px from the 28px button to the 48px header's edge, then 8 past it.
      gap={18}
      defaultOpen={defaultOpen}
      trigger={(trigger) => (
        <Button variant="ghost" size="sm" {...trigger}>
          <HistoryIcon className="size-3.5" />
          {s.history}
        </Button>
      )}
    >
      {(close) => (
        <div className="flex max-h-80 flex-col gap-1 overflow-y-auto p-2">
          <p className="px-2.5 pb-1 pt-1 text-xs text-text-tertiary">{s.historyNote}</p>
          <ul className="flex flex-col">
            <li className="flex items-center justify-between gap-2 px-2.5 py-1.5 text-sm text-text-primary">
              {s.version(detail.version)}
              <span className="text-xs text-text-tertiary">{s.current}</span>
            </li>
            {[...detail.versions].reverse().map((n) => (
              <li key={n} className="flex items-center justify-between gap-2 py-0.5 pl-2.5 pr-1 text-sm text-text-secondary">
                {s.version(n)}
                <Button
                  variant="ghost"
                  size="sm"
                  aria-label={`${s.restore} ${s.version(n)}`}
                  onClick={() => {
                    onRestore(n);
                    close();
                  }}
                >
                  {s.restore}
                </Button>
              </li>
            ))}
          </ul>
          {detail.versions.length === 0 && <p className="px-2.5 pb-1 text-xs text-text-tertiary">{s.noVersions}</p>}
        </div>
      )}
    </Popover>
  );
}
