'use client';
// The gateway in the status bar: whether Regent answers in the messaging apps
// right now, with its switch. This pill used to say "Gateway ready" whenever
// the engine answered, gateway or no gateway.
import { useState } from 'react';
import { gatewayBrief, gatewayLine } from '@/features/messaging/presentation/GatewayPanel';
import { Row } from '@/features/shell/presentation/StatusBarInfoPopovers';
import { StatusBarPopover } from '@/features/shell/presentation/StatusBarPopover';
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { setGatewayOn, useGateway } from '@/shared/state/gateway';
import { Button } from '@/shared/ui/Button';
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
  const words = t().messaging.gateway;
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const state = useGateway();
  const { gateway, busy } = state;
  const moving = busy === 'on' || busy === 'off' || gateway?.state === 'starting';
  const trouble = moving ? undefined : gatewayBrief(gateway?.trouble);
  const running = gateway?.state === 'running';
  const [dot, label] = moving
    ? ['bg-amber-500 animate-pulse', s.gatewayStarting]
    : trouble !== undefined
      ? ['bg-amber-500', trouble]
      : running
        ? ['bg-accent', s.gatewayOn]
        : ['bg-stroke-primary', s.gatewayOff];
  const fix = () => {
    setOpen(false);
    const app = gateway?.trouble?.app;
    router.push(app === undefined ? '/messaging' : `/messaging?app=${encodeURIComponent(app)}`);
  };
  return (
    <StatusBarPopover
      open={open}
      onToggle={() => setOpen((o) => !o)}
      onClose={() => setOpen(false)}
      label={trouble === undefined ? s.gatewayPanelLabel : `${s.gatewayPanelLabel}: ${trouble}`}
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
          <b className="block font-[580] text-text-primary">{words.title}</b>
          {trouble ?? gatewayLine(state)}
        </span>
        <Switch
          label={words.title}
          checked={running || busy === 'on'}
          disabled={gateway === undefined || busy !== undefined}
          onChange={(on) => void setGatewayOn(on)}
        />
      </div>
      {trouble !== undefined && (
        <div className="mb-2 flex gap-1.5">
          <Button size="sm" onClick={fix}>{words.fix}</Button>
          {/* Off for good: the warning goes with it. */}
          {gateway?.state === 'failed' && (
            <Button size="sm" variant="ghost" onClick={() => void setGatewayOn(false)}>{words.leaveOff}</Button>
          )}
        </div>
      )}
      <Row label={s.gatewayPanelModel} value={displayModel(gateway?.answersWith || (model ?? s.placeholder))} />
      <Row label={s.gatewayPanelSessions} value={activeSessions ?? s.placeholder} />
      <Row
        label={s.gatewayPanelCron}
        value={cronTotal !== undefined ? `${cronEnabled ?? 0}/${cronTotal}` : s.placeholder}
      />
    </StatusBarPopover>
  );
}
