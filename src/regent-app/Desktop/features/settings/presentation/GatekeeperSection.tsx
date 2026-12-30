'use client';
// Settings → Gatekeeper (Jev): off, watch or on, and whether it works on calls;
// the consent notice it needs the first time, where it runs, health, and the
// last few decisions. Thin: state lives in useGatekeeper; the keys stay under
// API Keys.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { Segmented } from '@/shared/ui/Segmented';
import { Switch } from '@/shared/ui/Switch';
import { GatekeeperRoutePanel } from '@/features/settings/presentation/GatekeeperRoutePanel';
import { FieldRow, Section } from '@/features/settings/presentation/primitives';
import { decisionLine, type JevMode, staysHere, todayLine, useGatekeeper } from '@/features/settings/viewmodels/useGatekeeper';
import { routeLabel } from '@/features/settings/viewmodels/useGatekeeperRoute';

const MODES: readonly JevMode[] = ['off', 'shadow', 'on'];

export function GatekeeperSection() {
  const s = t().settings.gatekeeper;
  const vm = useGatekeeper();
  /** The mode picked before consent was given. */
  const [asking, setAsking] = useState<JevMode>();
  const status = vm.status;
  const mode = status?.mode ?? 'off';
  const primary = status?.backends[0];

  const pick = (next: JevMode) => {
    // Consent first: the notice says what leaves the machine, then one write.
    const agreed = next === 'off' || status?.consent === true || staysHere(status);
    setAsking(agreed ? undefined : next);
    if (agreed) vm.setMode(next);
  };

  return (
    <Section title={s.title} description={s.description}>
      {status === undefined && vm.error === undefined && <Loader />}
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      {status !== undefined && (
        <>
          <FieldRow
            label={s.modeLabel}
            description={status.kill_switch ? s.killSwitch : s.modes[asking ?? mode].about}
            control={
              !status.kill_switch && (
                <Segmented
                  label={s.modeLabel}
                  options={MODES.map((id) => ({ id, label: s.modes[id].name }))}
                  value={asking ?? mode}
                  onChange={pick}
                />
              )
            }
          />
          <FieldRow
            label={s.callsLabel}
            description={mode === 'off' ? s.callsNeedMode : s.callsAbout}
            control={
              <Switch
                checked={vm.calls}
                disabled={vm.busy || mode === 'off' || status.kill_switch}
                label={s.callsLabel}
                onChange={vm.setCalls}
              />
            }
          />
          {asking && (
            <div className="my-3 rounded-lg border border-stroke-secondary bg-hover p-4">
              <h3 className="text-[15px] font-[620] text-text-primary">{s.consentTitle}</h3>
              <p className="mt-2 text-xs leading-relaxed text-text-secondary">{status.consent_notice}</p>
              <div className="mt-3 flex gap-2">
                <Button
                  size="sm"
                  disabled={vm.busy}
                  onClick={() => {
                    vm.setMode(asking);
                    setAsking(undefined);
                  }}
                >
                  {s.agree}
                </Button>
                <Button size="sm" variant="ghost" onClick={() => setAsking(undefined)}>
                  {s.cancel}
                </Button>
              </div>
            </div>
          )}

          <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.whereTitle}</h3>
          <GatekeeperRoutePanel saved={vm.refresh} />

          <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.healthTitle}</h3>
          {primary !== undefined && (
            <FieldRow
              label={s.route}
              description={[
                [routeLabel(primary.kind), primary.model].filter(Boolean).join(' · '),
                primary.has_key ? null : primary.kind === 'local' ? s.noModel : s.noKey,
                primary.kind === 'local' && status.backends.length === 1 ? s.here : null,
                primary.breaker && primary.breaker !== 'closed' ? s.paused : null,
              ]
                .filter(Boolean)
                .join('. ')}
              control={null}
            />
          )}
          <FieldRow label={s.today} description={todayLine(status)} control={null} />
          {status.model_drift && (
            <p className="py-1 text-xs text-text-secondary">{s.drift.replace('{model}', status.model_drift)}</p>
          )}
          {status.invalid && <p className="py-1 text-xs text-danger">{status.invalid}</p>}
          {status.warnings.map((w) => (
            <p key={w} className="py-1 text-xs text-text-secondary">
              {w}
            </p>
          ))}

          <div className="mt-6 flex items-center justify-between">
            <h3 className="text-[15px] font-[620] text-text-primary">{s.recentTitle}</h3>
            <Button size="sm" variant="ghost" disabled={vm.busy} onClick={vm.refresh}>
              {s.refresh}
            </Button>
          </div>
          {vm.recent.length === 0 ? (
            <p className="mt-1 text-xs text-text-tertiary">{s.recentNone}</p>
          ) : (
            <ul className="mt-1 space-y-1">
              {vm.recent.map((d) => (
                <li key={d.id} className="font-mono text-xs text-text-secondary">
                  {decisionLine(d)}
                </li>
              ))}
            </ul>
          )}
          <p className="mt-6 text-xs text-text-tertiary">{s.speed}</p>
        </>
      )}
    </Section>
  );
}
