'use client';
// The two vision routes, one row each: the vision model, and the pointing
// model Butler and Regent anywhere point with. Provider names come from the
// same configured-provider catalog as chat, so local/keyless and hosted
// entries stay distinct without a second discovery path.
import { Button } from '@/shared/ui/Button';
import { t } from '@/shared/i18n/t';
import { SelectField, TextInput } from '@/features/settings/presentation/primitives';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import type { MainModelsState } from '@/features/settings/viewmodels/useMainModels';
import { type VisionRoute, useVisionRoute } from '@/features/settings/viewmodels/useVisionRoute';

interface RowProps {
  cfg: ConfigState;
  vm: MainModelsState;
  route: VisionRoute;
  title: string;
  hint: string;
  followLabel: string;
}

function RouteRow({ cfg, vm, route, title, hint, followLabel }: RowProps) {
  const s = t().settings.model;
  const r = useVisionRoute(cfg, vm, route, followLabel, s.customModel);
  return (
    <div>
      <h3 className="text-[15px] font-[620] text-text-primary">{title}</h3>
      <p className="mt-1 text-xs text-text-tertiary">{hint}</p>
      <div className="mt-3 flex items-center gap-1.5">
        <SelectField
          label={s.providerLabel}
          value={r.provider}
          options={r.providerOptions}
          disabled={vm.loading || r.saving}
          onChange={r.selectProvider}
        />
        {r.explicit &&
          (r.freeText ? (
            <TextInput
              label={s.modelLabel}
              value={r.model}
              placeholder={s.freeModelPlaceholder}
              disabled={r.saving}
              onChange={r.setModel}
              onKeyDown={(event) => {
                if (event.key === 'Enter' && r.dirty) r.apply();
              }}
            />
          ) : (
            <SelectField
              label={s.modelLabel}
              value={r.model}
              options={r.modelOptions}
              disabled={r.saving}
              onChange={r.selectModel}
            />
          ))}
        <Button size="sm" disabled={!r.dirty || r.saving} onClick={r.apply}>
          {r.saving ? s.applying : s.apply}
        </Button>
      </div>
    </div>
  );
}

export function VisionModelSection({ cfg, vm }: { cfg: ConfigState; vm: MainModelsState }) {
  const s = t().settings.model;
  return (
    <div className="flex flex-col gap-5">
      <RouteRow
        cfg={cfg}
        vm={vm}
        route="vision"
        title={s.visionTitle}
        hint={s.visionHint}
        followLabel={s.visionAuto}
      />
      <RouteRow
        cfg={cfg}
        vm={vm}
        route="point"
        title={s.pointTitle}
        hint={s.pointHint}
        followLabel={s.pointSame}
      />
    </div>
  );
}
