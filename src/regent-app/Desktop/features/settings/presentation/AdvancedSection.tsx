'use client';
// Advanced: the numbers that nobody needs to touch, in one place. Each is a real
// config path, bound through the generic ConfigField engine.
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { Section } from '@/features/settings/presentation/primitives';
import { ConfigField, type ConfigControl } from '@/features/settings/presentation/ConfigField';
import { useConfig } from '@/features/settings/viewmodels/useConfig';

export function AdvancedSection() {
  const s = t().settings.advanced;
  const cfg = useConfig();
  const fields: readonly (readonly [path: string, label: string, hint: string, control: ConfigControl])[] = [
    ['context.max_tokens', s.keepLabel, s.keepHint, { kind: 'number', min: 1, step: 1000 }],
    ['context.trigger_fraction', s.sumLabel, s.sumHint, { kind: 'number', min: 0.1, max: 1, step: 0.05 }],
    ['context.protect_last_n', s.spareLabel, s.spareHint, { kind: 'number', min: 0, step: 1 }],
    ['limits.max_turn_tokens', s.mostLabel, s.mostHint, { kind: 'number', min: 1, step: 1000, none: s.noLimit }],
    ['limits.dollars_a_day', s.dayLabel, s.dayHint, { kind: 'number', min: 0, step: 1, none: s.noLimit }],
    ['cron.tick_interval_secs', s.tickLabel, s.tickHint, { kind: 'number', min: 1, step: 1 }],
  ];

  return (
    <Section title={s.title} description={s.description}>
      {cfg.loading && <Loader />}
      {cfg.error !== undefined && <ErrorState description={cfg.error} />}
      {!cfg.loading && cfg.error === undefined && (
        <>
          {fields.map(([path, label, hint, control]) => (
            <ConfigField key={path} cfg={cfg} path={path} label={label} description={hint} applyLabel={s.apply} control={control} />
          ))}
          {cfg.writeError !== undefined && <ErrorState compact description={cfg.writeError} />}
          {cfg.note !== undefined && <p className="mt-2 text-xs text-text-tertiary">{cfg.note}</p>}
        </>
      )}
    </Section>
  );
}
