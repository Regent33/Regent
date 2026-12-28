'use client';
// Settings → Model → the automatic-fallback switch (agents_defaults.auto_fallback,
// on by default) and, under it, the chain in plain words: which models chat
// will try after the main one, and which were skipped for a missing key. Both
// ride the validated config.set / model.get the rest of the page uses.
import { t } from '@/shared/i18n/t';
import { ConfigField } from '@/features/settings/presentation/ConfigField';
import { useFallbackChain } from '@/features/settings/viewmodels/useFallbackChain';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import type { MainModelsState } from '@/features/settings/viewmodels/useMainModels';

const PATH = 'agents_defaults.auto_fallback';

export function FallbackSwitch({ cfg, models }: { cfg: ConfigState; models: MainModelsState }) {
  const s = t().settings.model;
  // Re-read the chain whenever anything that shapes it was saved.
  const note = useFallbackChain(
    JSON.stringify([cfg.get(PATH), cfg.savingPath, models.primary, models.fallbacks, models.note]),
  );
  return (
    <div className="mt-4">
      <ConfigField
        cfg={cfg}
        path={PATH}
        label={s.autoFallbackLabel}
        description={s.autoFallbackHint}
        applyLabel={s.apply}
        control={{ kind: 'toggle' }}
      />
      {note !== undefined && (
        <p className={`mt-2 text-xs ${note.warn ? 'text-amber-500' : 'text-text-tertiary'}`}>{note.text}</p>
      )}
    </div>
  );
}
