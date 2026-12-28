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
import { VisionModelSection } from '@/features/settings/presentation/VisionModelSection';
import { useConfig } from '@/features/settings/viewmodels/useConfig';
import { useMainModels } from '@/features/settings/viewmodels/useMainModels';
import { useLocalServers } from '@/features/settings/viewmodels/useLocalServers';

export function ModelSection() {
  const s = t().settings.model;
  const cfg = useConfig();
  // One shared instance so the Fallback rows immediately see a Main model
  // change (dedup + display both read the same `primary`) instead of a
  // second config.get lagging behind.
  const models = useMainModels();
  // Servers you run, so llama.cpp & co. are choosable before any config.
  const local = useLocalServers();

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
        <div className="mt-6">
          {cfg.writeError !== undefined && <ErrorState compact description={cfg.writeError} />}
          {cfg.note !== undefined && <p className="mt-2 text-xs text-text-tertiary">{cfg.note}</p>}
        </div>
      )}

      <div className="mt-6">
        <h3 className="text-[15px] font-[620] text-text-primary">{s.auxiliaryTitle}</h3>
        {!cfg.loading && cfg.error === undefined ? (
          <div className="mt-2">
            <AuxiliaryModelsSection cfg={cfg} />
          </div>
        ) : (
          <p className="mt-1 text-xs text-text-tertiary">{s.auxiliaryNone}</p>
        )}
      </div>

    </Section>
  );
}
