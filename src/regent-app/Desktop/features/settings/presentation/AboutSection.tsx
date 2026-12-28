'use client';
// About: Regent's icon, its version, what leaves this computer, where he comes
// from, and the report file for a bug report.
import { APP_VERSION } from '@/app/config/constants';
import appIcon from '@/src-tauri/icons/128x128.png';
import { openExternal } from '@/shared/infrastructure/opener';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ReportPanel } from '@/features/settings/presentation/ReportPanel';
import { useReport } from '@/features/settings/viewmodels/useReport';

const HOME = 'https://github.com/Regent33/Regent';

export function AboutSection() {
  const s = t().settings.about;
  const report = useReport();
  return (
    <div className="flex flex-col items-center px-6 pt-14 pb-6 text-center">
      <img src={appIcon} alt="" width={72} height={72} className="size-18 rounded-2xl" />
      <p className="mt-4 text-xl font-[640] text-text-primary">{s.name}</p>
      <p className="mt-1 text-sm text-text-secondary">
        {s.version} {APP_VERSION}
      </p>
      <p data-words className="mt-6 max-w-[58ch] text-[13px] leading-relaxed text-pretty text-text-secondary">{s.privacy}</p>
      <p className="mt-3 text-[13px] text-text-secondary">{s.licence}</p>
      <div className="mt-4 flex flex-wrap justify-center gap-2">
        <Button size="sm" variant="secondary" onClick={() => openExternal(`${HOME}/releases/latest`)}>{s.news}</Button>
        <Button size="sm" variant="secondary" onClick={() => openExternal(HOME)}>{s.source}</Button>
        <Button size="sm" variant="secondary" onClick={() => openExternal(`${HOME}/issues`)}>{s.issue}</Button>
      </div>
      <div className="mt-8 flex w-full justify-center">
        <ReportPanel report={report} />
      </div>
    </div>
  );
}
