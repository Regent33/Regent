'use client';
// The status bar's word that a newer Regent is out. It opens the update card;
// on a Mac, where Regent has no Setup, it opens the release page.
import { APP_VERSION } from '@/app/config/constants';
import { closeWarning } from '@/features/jobs/domain/jobs';
import { useJobs } from '@/features/jobs/viewmodels/useJobs';
import { RELEASES_URL } from '@/features/shell/domain/updateStatus';
import { UpdateCard } from '@/features/shell/presentation/UpdateCard';
import { type Step, useAppUpdate } from '@/features/shell/viewmodels/useAppUpdate';
import { useUpdateStatus } from '@/features/shell/viewmodels/useUpdateStatus';
import { t } from '@/shared/i18n/t';
import { openExternal } from '@/shared/infrastructure/opener';
import { IS_MAC } from '@/shared/kernel/pathLinks';
import { Popover, type PopoverTrigger } from '@/shared/ui/Popover';

const openNotes = () => openExternal(RELEASES_URL);

function label(step: Step): string {
  const s = t().appUpdate;
  if (step.at === 'downloading') return s.labelDownloading(step.percent);
  return step.at === 'ready' ? s.labelReady : s.label;
}

export function UpdateNotice() {
  const s = t().appUpdate;
  const status = useUpdateStatus();
  const update = useAppUpdate();
  const jobs = closeWarning(useJobs().length);
  if (status === null) return null;

  const have = status.current || APP_VERSION;
  const button = (props: Partial<PopoverTrigger>) => (
    <button
      type="button"
      title={s.hint(status.latest, have)}
      className="flex cursor-pointer items-center gap-1 tabular-nums text-accent-hover hover:text-text-primary"
      {...props}
    >
      <span aria-hidden className="size-1.5 rounded-full bg-accent" />
      {label(update.step)}
    </button>
  );
  if (IS_MAC) return button({ onClick: openNotes });
  return (
    <Popover label={s.title(status.latest)} trigger={button} side="up" width="w-80">
      {(close) => (
        <UpdateCard
          step={update.step}
          have={have}
          latest={status.latest}
          jobs={jobs}
          onDownload={update.download}
          onCancel={update.cancel}
          onOpen={update.open}
          onNotes={openNotes}
          onLater={close}
        />
      )}
    </Popover>
  );
}
