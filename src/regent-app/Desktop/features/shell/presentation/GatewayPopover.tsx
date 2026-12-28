'use client';
// The gateway in the status bar: whether Regent answers in the messaging apps
// right now, with its switch. This pill used to say "Gateway ready" whenever
// the engine answered, gateway or no gateway.
import { useState } from 'react';
import { gatewayLine, gatewayWhy } from '@/features/messaging/presentation/GatewayPanel';
import { Row } from '@/features/shell/presentation/StatusBarInfoPopovers';
import { StatusBarPopover } from '@/features/shell/presentation/StatusBarPopover';
import { t } from '@/shared/i18n/t';
import { setGatewayOn, useGateway } from '@/shared/state/gateway';
import { displayModel } from '@/shared/ui/displayModel';
import { Switch } from '@/shared/ui/Switch';

export interface GatewayPopoverProps {
  readonly model?: string;
  readonly activeSessions?: number;
  readonly cronEnabled?: number;
  readonly cronTotal?: number;
}

export function GatewayPopover({ model, activeSessions, cronEnabled, cronTotal }: GatewayPopoverProps) {
  const s = t().shell.status;
  const [open, setOpen] = useState(false);
  const state = useGateway();
  const { gateway, busy } = state;
  const moving = busy === 'on' || busy === 'off' || gateway?.state === 'starting';
  const why = gatewayWhy(gateway?.trouble);
  const running = gateway?.state === 'running';
  const [dot, label] = moving
    ? ['bg-amber-500 animate-pulse', s.gatewayStarting]
    : // Nothing set up yet is no trouble: it is just off.
      why !== undefined && gateway?.trouble?.code !== 'nothing_set_up'
      ? ['bg-amber-500', s.gatewayTrouble]
      : running
        ? ['bg-accent', s.gatewayOn]
        : ['bg-stroke-primary', s.gatewayOff];
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={() => setOpen(false)}
      label={s.gatewayPanelLabel}
      widthClassName="w-72"
      triggerContent={
        <span className="flex items-center gap-1.5">
          <span aria-hidden className={`size-1.5 rounded-full ${dot}`} />
          {label}
        </span>
      }
    >
      <div className="mb-1.5 flex items-center justify-between gap-4 border-b border-stroke-tertiary pb-2 text-xs">
        <span className="text-text-secondary">
          <b className="block font-[580] text-text-primary">{t().messaging.gateway.title}</b>
          {why ?? gatewayLine(state)}
        </span>
        <Switch
          label={t().messaging.gateway.title}
          checked={running || busy === 'on'}
          disabled={gateway === undefined || busy !== undefined}
          onChange={(on) => void setGatewayOn(on)}
        />
      </div>
      <Row label={s.gatewayPanelModel} value={displayModel(gateway?.answersWith || (model ?? s.placeholder))} />
      <Row label={s.gatewayPanelSessions} value={activeSessions ?? s.placeholder} />
      <Row
        label={s.gatewayPanelCron}
        value={cronTotal !== undefined ? `${cronEnabled ?? 0}/${cronTotal}` : s.placeholder}
      />
    </StatusBarPopover>
  );
}
