'use client';
// The agents/cron status-bar popovers. Every one is a pure
// display of data the shell already fetches — useStatus's status.get probe,
// useStatusSummary's cron.list/agents.list/status.get polling. None of these
// issue their own RPC call.
import { useState, type ReactNode } from 'react';
import { t } from '@/shared/i18n/t';
import { StatusBarPopover } from '@/features/shell/presentation/StatusBarPopover';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { Button } from '@/shared/ui/Button';
import { NamedPicture } from '@/shared/ui/shades/NamedPicture';
import { personName } from '@/shared/ui/personName';

export function Row({ label, value }: { label: string; value: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-4 py-0.5 text-xs">
      <span className="text-text-tertiary">{label}</span>
      <span className="tabular-nums text-text-primary">{value}</span>
    </div>
  );
}

function formatEpoch(seconds: number | undefined, never: string): string {
  if (seconds === undefined) return never;
  return new Date(seconds * 1000).toLocaleString();
}

export interface AgentsPopoverProps {
  readonly agentsCount?: number;
  readonly agentNames?: readonly string[];
  readonly activeSessions?: number;
}

export function AgentsPopover({ agentsCount, agentNames = [], activeSessions }: AgentsPopoverProps) {
  const s = t().shell.status;
  const router = useRouter();
  const [open, setOpen] = useState(false);
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={() => setOpen(false)}
      label={s.agentsPanelLabel}
      triggerContent={`${s.agents} ${agentsCount ?? s.placeholder}`}
    >
      {agentNames.length > 0 && (
        <ul className="mb-2 grid grid-cols-3 gap-x-2 gap-y-2.5 border-b border-stroke-tertiary pb-2.5">
          {agentNames.map((name) => (
            <li key={name} className="flex min-w-0 flex-col items-center gap-1">
              <NamedPicture owner="agent" name={name} px={2} alive />
              <span className="max-w-full truncate text-[11px] text-text-secondary">{personName(name)}</span>
            </li>
          ))}
        </ul>
      )}
      <Row label={s.agentsPanelCount} value={agentsCount ?? s.placeholder} />
      <Row label={s.agentsPanelActive} value={activeSessions ?? s.placeholder} />
      <Button
        size="sm"
        variant="secondary"
        className="mt-2 w-full"
        onClick={() => {
          setOpen(false);
          router.push('/agents');
        }}
      >
        {s.agentsOpen}
      </Button>
    </StatusBarPopover>
  );
}

export interface CronPopoverProps {
  readonly cronEnabled?: number;
  readonly cronTotal?: number;
  readonly cronNextRunAt?: number;
}

export function CronPopover({ cronEnabled, cronTotal, cronNextRunAt }: CronPopoverProps) {
  const s = t().shell.status;
  const cronText = t().cron;
  const [open, setOpen] = useState(false);
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={() => setOpen(false)}
      label={s.cronPanelLabel}
      triggerContent={`${s.cron} ${cronTotal !== undefined ? `${cronEnabled ?? 0}/${cronTotal}` : s.placeholder}`}
    >
      <Row label={s.cronPanelEnabled} value={cronEnabled ?? s.placeholder} />
      <Row label={s.cronPanelTotal} value={cronTotal ?? s.placeholder} />
      <Row label={cronText.nextRun} value={formatEpoch(cronNextRunAt, cronText.never)} />
    </StatusBarPopover>
  );
}
