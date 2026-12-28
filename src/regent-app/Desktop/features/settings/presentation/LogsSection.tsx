'use client';
// Settings, Logs: what Regent wrote down about its own work, newest first.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { copyText } from '@/shared/infrastructure/clipboard';
import { Button } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { SearchField } from '@/shared/ui/SearchField';
import { Segmented } from '@/shared/ui/Segmented';
import type { LogLevel, LogLine } from '@/features/settings/domain/logLines';
import { Section, SelectField } from '@/features/settings/presentation/primitives';
import { type LogFilter, type LogName, useLogs } from '@/features/settings/viewmodels/useLogs';

const FILTERS: readonly LogFilter[] = ['all', 'warn', 'error', 'safety'];
const TONE: Record<LogLevel, string> = { info: 'text-text-tertiary', warn: 'text-warning', error: 'text-danger' };

export function LogsSection() {
  const s = t().settings.logs;
  const vm = useLogs();
  const [copied, setCopied] = useState(false);
  const today = vm.days[0];
  return (
    <Section title={s.title} description={s.description}>
      <div className="flex flex-wrap items-center gap-2">
        <SearchField
          className="min-w-52 flex-1"
          label={s.search}
          placeholder={s.search}
          value={vm.query}
          onChange={(e) => vm.setQuery(e.target.value)}
        />
        <Segmented
          label={s.filter}
          options={FILTERS.map((id) => ({ id, label: s.filters[id] }))}
          value={vm.filter}
          onChange={vm.setFilter}
        />
      </div>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        {vm.logs.length > 1 && (
          <div className="w-44">
            <SelectField
              label={s.which}
              value={vm.log}
              options={vm.logs.map((id) => ({ value: id, label: s.names[id] }))}
              onChange={(next) => vm.setLog(next as LogName)}
            />
          </div>
        )}
        {vm.log === 'engine' && vm.days.length > 1 && (
          <div className="w-40">
            <SelectField
              label={s.day}
              value={vm.day || today || ''}
              options={vm.days.map((day) => ({ value: day, label: day === today ? s.newest : day }))}
              // The newest by name, so the page goes on with the next day's file.
              onChange={(next) => vm.setDay(next === today ? '' : next)}
            />
          </div>
        )}
        <span className="flex-1" />
        <Button
          size="sm"
          variant="ghost"
          disabled={vm.entries.length === 0}
          onClick={() => void copyText(vm.raw()).then((ok) => { setCopied(ok); setTimeout(() => setCopied(false), 1500); })}
        >
          {copied ? s.copied : s.copy}
        </Button>
      </div>

      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      {!vm.ready && vm.error === undefined && <Loader />}
      {vm.ready && vm.entries.length === 0 && (
        <EmptyState title={vm.query.trim() !== '' || vm.filter !== 'all' ? s.nothingFound : s.nothingYet} />
      )}
      {vm.entries.length > 0 && (
        <ol aria-label={s.title} className="mt-3 rounded-lg bg-well py-1 text-xs">
          {vm.entries.map((entry, i) => <Entry key={`${entry.time ?? ''}${vm.entries.length - i}`} entry={entry} />)}
        </ol>
      )}
      {vm.more && <p className="mt-2 text-xs text-text-tertiary">{s.more}</p>}
      {vm.path !== undefined && <p className="mt-2 text-xs break-all text-text-tertiary">{vm.path}</p>}
    </Section>
  );
}

function Entry({ entry }: { entry: LogLine }) {
  const s = t().settings.logs;
  return (
    <li className="grid grid-cols-[3.75rem_3.75rem_minmax(0,1fr)] gap-x-2 px-3 py-1 leading-[1.5]">
      <span className="tabular-nums text-text-tertiary">{entry.time}</span>
      <span className={TONE[entry.level]}>{s.levels[entry.level]}</span>
      <span className="min-w-0 wrap-anywhere whitespace-pre-wrap text-text-primary">
        {entry.text}
        {entry.from !== undefined && <span className="ml-2 text-text-tertiary">{entry.from}</span>}
      </span>
    </li>
  );
}
