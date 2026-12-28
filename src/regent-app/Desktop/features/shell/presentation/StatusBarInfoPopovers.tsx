'use client';
// The agents/cron/context status-bar popovers. Every one is a pure
// display of data the shell already fetches — useStatus's status.get probe,
// useStatusSummary's cron.list/agents.list/status.get polling, and
// deaconBus's usage slice — none of these issue their own RPC call.
import { useState, type ReactNode } from 'react';
import { t } from '@/shared/i18n/t';
import { useCompactionImminent, useContextSnapshot, useUsageSnapshot } from '@/shared/state/deaconBus';
import { useActiveSession } from '@/shared/state/activeSession';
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

export interface ContextPopoverProps {
  readonly contextPercent?: number;
}

const num = (n: number): string => n.toLocaleString();

/** Context fill, plus the compaction landmark. The trigger shows how full the
 * window is — NOT what the turn spent; an agentic turn re-sends the prompt per
 * tool call, so spend/window is a ratio that means nothing and reads past 100%.
 * Spend still earns its place in the panel, labeled as spend. */
export function ContextPopover({ contextPercent }: ContextPopoverProps) {
  const s = t().shell.status;
  const activeSession = useActiveSession();
  const usage = useUsageSnapshot(activeSession);
  const context = useContextSnapshot(activeSession);
  const compactSoon = useCompactionImminent(activeSession);
  const [open, setOpen] = useState(false);
  const compactAt =
    context?.compactAtTokens === undefined
      ? s.contextPanelCompactNever
      : `${num(context.compactAtTokens)} (${Math.round((context.compactAtTokens / context.maxContextTokens) * 100)}%)`;
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={() => setOpen(false)}
      label={s.contextPanelLabel}
      align="right"
      triggerContent={
        // Colour is a hint, never the only signal — the title carries the
        // same warning for screen readers and for anyone who can't see amber.
        <span className={compactSoon ? 'text-amber-500' : undefined} title={compactSoon ? s.contextCompactSoon : s.contextPanelLabel}>
          {s.context} {contextPercent !== undefined ? `${contextPercent}%` : s.placeholder}
        </span>
      }
    >
      {context === undefined && usage === undefined ? (
        <p className="max-w-56 text-xs text-pretty text-text-secondary">{s.contextPanelEmpty}</p>
      ) : (
        <>
          <Row label={s.contextPanelUsed} value={context ? num(context.contextTokens) : s.placeholder} />
          <Row label={s.contextPanelSchemas} value={context ? num(context.toolSchemaTokens) : s.placeholder} />
          <Row label={s.contextPanelMax} value={context ? num(context.maxContextTokens) : s.placeholder} />
          <Row label={s.contextPanelCompactAt} value={context ? compactAt : s.placeholder} />
          <Row label={s.contextPanelInput} value={usage ? num(usage.inputTokens) : s.placeholder} />
          <Row label={s.contextPanelOutput} value={usage ? num(usage.outputTokens) : s.placeholder} />
          <Row
            label={s.contextPanelLastRequest}
            value={usage?.lastRequestInputTokens !== undefined ? num(usage.lastRequestInputTokens) : s.placeholder}
          />
          {usage !== undefined && !usage.complete && (
            <p className="mt-1 text-[10px] text-amber-500">{s.contextPanelIncomplete}</p>
          )}
        </>
      )}
    </StatusBarPopover>
  );
}
