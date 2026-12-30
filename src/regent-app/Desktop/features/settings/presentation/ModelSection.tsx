'use client';

// Model section: the main model (provider, model and a centered Apply, in
// MainModelPicker), the picture model, the fallbacks and the models for other tasks.
import { t } from '@/shared/i18n/t';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Section } from '@/features/settings/presentation/primitives';
import { EffortRows } from '@/features/settings/presentation/EffortRows';
import { MainModelPicker } from '@/features/settings/presentation/MainModelPicker';
import { MainModelsSection } from '@/features/settings/presentation/MainModelsSection';
import { FallbackSwitch } from '@/features/settings/presentation/FallbackSwitch';
import { AuxiliaryModelsSection } from '@/features/settings/presentation/AuxiliaryModelsSection';
import { MixturesSection } from '@/features/settings/presentation/MixturesSection';
import { VisionModelSection } from '@/features/settings/presentation/VisionModelSection';
import { useConfig } from '@/features/settings/viewmodels/useConfig';
import { useMainModels } from '@/features/settings/viewmodels/useMainModels';
import { useLocalServers } from '@/features/settings/viewmodels/useLocalServers';
import { useNamedModels } from '@/features/settings/viewmodels/useNamedModels';

export function ModelSection() {
  const s = t().settings.model;
  const cfg = useConfig();
  // One shared instance so the Fallback rows immediately see a Main model
  // change (dedup + display both read the same `primary`) instead of a
  // second config.get lagging behind.
  const models = useMainModels();
  // Servers you run, so llama.cpp & co. are choosable before any config.
  const local = useLocalServers();
  const named = useNamedModels();

  return (
    <Section title={s.title} description={s.description}>
      <MainModelPicker vm={models} local={local} />
      <EffortRows />
      {cfg.error && <ErrorState compact description={cfg.error} />}
      {!cfg.loading && cfg.error === undefined && (
        <div className="mt-6 border-t border-stroke-tertiary pt-4">
          <VisionModelSection cfg={cfg} vm={models} />
        </div>
      )}

      <div className="mt-6 border-t border-stroke-tertiary pt-4">
        <MainModelsSection vm={models} />
        {!cfg.loading && cfg.error === undefined && <FallbackSwitch cfg={cfg} models={models} />}
      </div>

      {!cfg.loading && cfg.error === undefined && (
        <>
          <div className="mt-6 border-t border-stroke-tertiary pt-4">
            <h3 className="text-[15px] font-[620] text-text-primary">{s.jobs.title}</h3>
            <p className="mt-0.5 max-w-[62ch] text-[13px] text-pretty text-text-secondary">{s.jobs.about}</p>
            <AuxiliaryModelsSection cfg={cfg} models={named} />
          </div>
          <div className="mt-6 border-t border-stroke-tertiary pt-4">
            <MixturesSection cfg={cfg} models={named} />
          </div>
          <div className="mt-4" role="status">
            {cfg.writeError !== undefined && <ErrorState compact description={cfg.writeError} />}
            {cfg.note !== undefined && <p className="mt-2 text-xs text-text-tertiary">{cfg.note}</p>}
          </div>
        </>
      )}
    </Section>
  );
}
