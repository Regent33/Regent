'use client';
// A job to set up, or one to change: what Regent does, its name, and when.
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { Overlay } from '@/shared/ui/Overlay';
import { useEscape } from '@/shared/ui/useEscape';
import { CONTROL, Labeled } from '@/features/settings/presentation/primitives';
import type { CronJobRow } from '@/features/cron/domain/job';
import { appOf } from '@/features/cron/domain/words';
import type { CronJobsState } from '@/features/cron/viewmodels/useCronJobs';
import { useJobForm } from '@/features/cron/viewmodels/useJobForm';
import { WhenField } from '@/features/cron/presentation/WhenField';

export function JobForm({ job, save, closing, onClose }: {
  /** The one to change; a new one without it. */
  job?: CronJobRow;
  save: CronJobsState['save'];
  closing: boolean;
  onClose: () => void;
}) {
  const words = t().cron;
  const s = words.form;
  const router = useRouter();
  const form = useJobForm(job, save);
  const app = appOf(job?.target);
  const title = job === undefined ? words.newJob : s.changeTitle;
  useEscape(onClose);
  return (
    <Overlay small label={title} closeLabel={s.close} closing={closing} onClose={onClose}>
      <form
        className="min-h-0 space-y-4 overflow-y-auto px-7 pt-5.5 pb-6"
        onSubmit={(e) => {
          e.preventDefault();
          void form.submit().then((saved) => saved && onClose());
        }}
      >
        <h2 className="pr-10 text-xl font-[640] tracking-[-0.018em]">{title}</h2>
        <label className="block">
          <span className="text-sm font-medium text-text-primary">{s.what}</span>
          <textarea
            data-autofocus
            aria-describedby="job-what-hint"
            className={`${CONTROL} mt-1 min-h-22 resize-y`}
            value={form.prompt}
            placeholder={s.example}
            onChange={(e) => form.setPrompt(e.target.value)}
          />
          <span id="job-what-hint" className="mt-1 block text-xs text-pretty text-text-secondary">
            {s.whatHint}
          </span>
        </label>
        <Labeled label={s.name}>
          <input className={CONTROL} maxLength={80} value={form.name} onChange={(e) => form.setName(e.target.value)} onBlur={form.nameLeft} />
        </Labeled>
        <WhenField form={form} />
        <p className="text-xs text-pretty text-text-secondary">{app === undefined ? s.open : s.openApp(app)}</p>
        {form.error !== undefined && (
          <p role="alert" className="text-[13px] text-pretty wrap-anywhere text-danger">
            {form.error}
          </p>
        )}
        <div className="flex flex-wrap items-center gap-2 pt-1">
          <Button type="submit" disabled={!form.ready || form.busy}>
            {s.save}
          </Button>
          {job === undefined && (
            <Button variant="ghost" onClick={() => router.push(`/?draft=${encodeURIComponent(form.asked)}`)}>
              {s.inChat}
            </Button>
          )}
        </div>
      </form>
    </Overlay>
  );
}
