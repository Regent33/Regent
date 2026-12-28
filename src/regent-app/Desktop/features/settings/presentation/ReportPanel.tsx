'use client';
// "Report a problem": says what the report file holds and leaves out before
// it is written, then where it is.
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import type { ReportState } from '@/features/settings/viewmodels/useReport';

function Items({ title, items }: { title: string; items: readonly string[] }) {
  return (
    <div>
      <h4 className="text-xs font-medium text-text-primary">{title}</h4>
      <ul className="mt-1 list-disc space-y-0.5 pl-4 text-xs text-text-secondary">
        {items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  );
}

export function ReportPanel({ report }: { report: ReportState }) {
  const s = t().settings.about.report;
  return (
    <section aria-label={s.title} className="w-full max-w-md border-t border-stroke-tertiary pt-6 text-left">
      <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
      <p className="mt-1 text-xs text-text-secondary">{s.hint}</p>
      <div className="mt-4 grid gap-4 sm:grid-cols-2">
        <Items title={s.inside} items={s.insideItems} />
        <Items title={s.outside} items={s.outsideItems} />
      </div>
      <p className="mt-4 text-xs text-text-secondary">{s.note}</p>
      <Button size="sm" className="mt-4" disabled={report.saving} onClick={report.save}>
        {report.saving ? s.saving : s.save}
      </Button>
      {report.path !== undefined && (
        <div className="mt-3 text-xs">
          <p role="status" className="break-all text-text-secondary">
            <span className="font-medium text-text-primary">{s.saved}</span> {report.path}
          </p>
          <Button variant="textStrong" size="sm" className="-ml-3" onClick={report.show}>
            {s.show}
          </Button>
        </div>
      )}
      {report.error !== undefined && <ErrorState compact description={report.error} />}
    </section>
  );
}
