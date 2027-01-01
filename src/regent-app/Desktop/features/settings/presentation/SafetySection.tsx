'use client';
// Auto-approval and command isolation are independent engine policies.
import { useSandbox } from '../viewmodels/useSandbox';
import { HiddenApps } from './HiddenApps';
import { SandboxPanel } from './SandboxPanel';
import { useState } from 'react';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { Section } from '@/features/settings/presentation/primitives';
import { ConfigField } from '@/features/settings/presentation/ConfigField';
import { useConfig } from '@/features/settings/viewmodels/useConfig';

const SPEEDS = ['slow', 'normal', 'fast'] as const;

export function SafetySection() {
  const s = t().settings.safety;
  const cfg = useConfig();
  const sandbox = useSandbox();
  const [asking, setAsking] = useState(false);

  return (
    <Section title={s.title}>
      {asking && (
        <ConfirmDialog
          title={s.autoAsk.title}
          description={s.autoAsk.text}
          confirmLabel={s.autoAsk.yes}
          cancelLabel={s.sandbox.cancel}
          onConfirm={() => {
            setAsking(false);
            cfg.set('tools.auto_approve', true);
          }}
          onCancel={() => setAsking(false)}
        />
      )}
      {cfg.loading && <Loader />}
      {cfg.error !== undefined && <ErrorState description={cfg.error} />}
      {!cfg.loading && cfg.error === undefined && (
        <>
          <ConfigField
            cfg={{ ...cfg, set: (path, value) => (value === true ? setAsking(true) : cfg.set(path, value)) }}
            path="tools.auto_approve"
            label={s.autoApproveLabel}
            description={s.autoApproveHint}
            applyLabel={s.apply}
            control={{ kind: 'toggle' }}
          />
          <ConfigField
            cfg={cfg}
            path="tools.ask_before_final"
            label={cfg.get('tools.auto_approve') === true ? s.askFirstLabel : s.ownHandsLabel}
            description={cfg.get('tools.auto_approve') === true ? s.askFirstHint : s.ownHandsHint}
            applyLabel={s.apply}
            control={{ kind: 'toggle' }}
          />
          <ConfigField
            cfg={cfg}
            path="tools.jobs_run_programs"
            label={s.jobProgramsLabel}
            description={s.jobProgramsHint}
            applyLabel={s.apply}
            control={{ kind: 'toggle' }}
          />
          <ConfigField
            cfg={cfg}
            path="tools.jobs_go_on"
            label={s.jobsGoOnLabel}
            description={s.jobsGoOnHint}
            applyLabel={s.apply}
            control={{ kind: 'toggle' }}
          />
          <ConfigField
            cfg={cfg}
            path="tools.practice"
            label={s.practiceLabel}
            description={s.practiceHint}
            applyLabel={s.apply}
            control={{ kind: 'toggle' }}
          />
          <ConfigField
            cfg={cfg}
            path="tools.pointer_speed"
            label={s.speedLabel}
            description={s.speedHint}
            applyLabel={s.apply}
            control={{ kind: 'select', options: SPEEDS.map((value) => ({ value, label: s.speeds[value] })) }}
          />
          {cfg.writeError !== undefined && <ErrorState compact description={cfg.writeError} />}
          {cfg.note !== undefined && <p className="mt-2 text-xs text-text-tertiary">{cfg.note}</p>}
        </>
      )}
      <HiddenApps />
      <SandboxPanel vm={sandbox} />
    </Section>
  );
}
