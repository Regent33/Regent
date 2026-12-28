'use client';
// The switch for the gateway, how it is doing in plain words, which model the
// chats get, and whether it starts by itself. On the Messaging page and in
// Settings, over one state (`shared/state/gateway`).
import { useEffect, useState } from 'react';
import { language, t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { type Gateway, type GatewayState, setGatewayAtLogin, setGatewayModel, setGatewayOn, useGateway } from '@/shared/state/gateway';
import { displayModel } from '@/shared/ui/displayModel';
import { Switch } from '@/shared/ui/Switch';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import { appLook } from './appLook';

const SAME = '';

/** One line: what it does now. */
export function gatewayLine({ gateway, busy }: GatewayState): string {
  const s = t().messaging.gateway;
  if (busy === 'on' || gateway?.state === 'starting') return s.starting;
  if (busy === 'off') return s.stopping;
  if (gateway === undefined) return s.unknown;
  // One from an older version doesn't say where it answers.
  if (gateway.state === 'running' && gateway.apps.length === 0) return t().shell.status.gatewayOn;
  if (gateway.state === 'running') return s.running(new Intl.ListFormat(language()).format(gateway.apps.map((id) => appLook(id).name)));
  return gateway.state === 'failed' ? s.failed : s.stopped;
}

/** Why something doesn't work and what to do, or undefined when all is well. */
export function gatewayWhy(trouble: Gateway['trouble']): string | undefined {
  const s = t().messaging.gateway.why;
  if (trouble === undefined) return undefined;
  const app = trouble.app === undefined ? '' : appLook(trouble.app).name;
  switch (trouble.code) {
    case 'nothing_set_up': return s.nothingSetUp;
    case 'refused': return s.refused(app);
    case 'busy': return s.busy(app);
    case 'offline': return s.offline(app);
    case 'address': return s.address(trouble.detail);
    case 'config': return s.config;
    case 'no_program': return s.noProgram;
    default: return s.ended;
  }
}

/** The reasons whose own words help somebody who asks for help. */
const TOLD = new Set(['refused', 'offline', 'config', 'ended']);

export function GatewayPanel() {
  const s = t().messaging.gateway;
  const state = useGateway();
  const { gateway, busy, error } = state;
  const models = useModels();
  const on = busy === 'on' || (busy !== 'off' && (gateway?.state === 'running' || gateway?.state === 'starting'));
  const why = gatewayWhy(gateway?.trouble);
  const model = gateway?.model ?? SAME;
  const options = [
    { value: SAME, label: s.sameModel },
    // One set in the terminal that no list has stays the one that is shown.
    ...(model !== SAME && !models.some((m) => m.value === model) ? [{ value: model, label: displayModel(model) }] : []),
    ...models,
  ];
  return (
    <section aria-label={s.title} className="rounded-xl bg-surface-raised px-4.5 py-1.5 shadow-[inset_0_0_0_1px_var(--stroke-secondary)]">
      <FieldRow
        fit
        label={s.title}
        description={
          <span role="status">
            {gatewayLine(state)}
            {why !== undefined && busy === undefined && (
              <span className="mt-1 block max-w-[62ch] text-text-primary">
                {why}
                {TOLD.has(gateway?.trouble?.code ?? '') && gateway?.trouble?.detail !== '' && (
                  <span className="mt-0.5 block text-xs break-words text-text-tertiary">{gateway?.trouble?.detail}</span>
                )}
              </span>
            )}
            {error !== undefined && <span className="mt-1 block break-words text-text-primary">{error}</span>}
          </span>
        }
        control={
          <Switch
            label={s.title}
            checked={on}
            disabled={gateway === undefined || busy !== undefined}
            onChange={(next) => void setGatewayOn(next)}
          />
        }
      />
      <FieldRow
        label={s.model}
        description={gateway?.model === undefined && gateway !== undefined ? `${s.sameModel}: ${displayModel(gateway.answersWith)}` : s.modelAbout}
        control={
          <SelectField
            label={s.model}
            value={model}
            options={options}
            disabled={gateway === undefined || busy !== undefined}
            onChange={(next) => void setGatewayModel(next === SAME ? undefined : next)}
          />
        }
      />
      <FieldRow
        fit
        label={s.atLogin}
        description={s.atLoginAbout}
        control={
          <Switch
            label={s.atLogin}
            checked={gateway?.atLogin === true}
            disabled={gateway === undefined || busy !== undefined}
            onChange={(next) => void setGatewayAtLogin(next)}
          />
        }
      />
      {gateway?.address !== undefined && (
        <p className="pb-3 text-[13px] text-text-secondary">{s.address(`${gateway.address}/webhook/`)}</p>
      )}
    </section>
  );
}

/** The models the composer offers too, each with its provider. */
function useModels() {
  const [models, setModels] = useState<readonly { value: string; label: string }[]>([]);
  useEffect(() => {
    let alive = true;
    void deaconRequest<{ id: string; display_name: string }[]>('model.list', {}).then((r) => {
      if (!alive || !r.ok || !Array.isArray(r.value)) return;
      // The setting needs the provider's name in front.
      const named = r.value.filter((m) => m.id.includes('/'));
      setModels(named.map((m) => ({ value: m.id, label: displayModel(m.display_name) })));
    });
    return () => {
      alive = false;
    };
  }, []);
  return models;
}
