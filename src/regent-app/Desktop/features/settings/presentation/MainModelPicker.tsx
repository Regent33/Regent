'use client';
// The Hermes "Main model" control: a Provider <select> + a Model <select>
// (a configured provider's models) OR a free-text model input (a configured
// provider with no listed models), a Key picker when the provider holds more
// than one stored key, and a centered Apply that arms only when the selection
// differs from the applied model. Writes agents_defaults.primary — the SAME
// canonical value the deacon resolves chat through and the Fallback rows below
// read to exclude duplicates (see useMainModels; `vm` is shared with
// MainModelsSection so both stay in sync).
import { useEffect, useState } from 'react';
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { modelName } from '@/shared/ui/displayModel';
import { openExternal } from '@/shared/infrastructure/opener';
import { USAGE } from '@/shared/kernel/plan';
import { priceOf, usePrices } from '@/shared/state/modelPrices';
import { SelectField, TextInput } from '@/features/settings/presentation/primitives';
import { KeyPickerField } from '@/features/settings/presentation/KeyPickerField';
import { type MainModelsState, providerName, withKeySlot } from '@/features/settings/viewmodels/useMainModels';
import type { LocalServersState } from '@/features/settings/viewmodels/useLocalServers';
import { withCode } from '@/features/settings/presentation/LocalModelsSection';
import { ADD_LOCAL, addOptions, localStatus, serverFor } from '@/features/settings/domain/localServers';

// Sentinel option value for "Custom…" — never a real model id.
const CUSTOM = '__custom__';

export function MainModelPicker({ vm, local }: { vm: MainModelsState; local?: LocalServersState }) {
  const s = t().settings.model;
  const keyLabel = t().settings.mainModels.keyLabel;
  const [provider, setProvider] = useState('');
  const [model, setModel] = useState('');
  // The pending key slot (1 = base key); part of the selection, applied with it.
  const [slot, setSlot] = useState(1);
  // "Custom…" picked from the model select — free-text entry even when the
  // provider has a catalog, so any model id can be added manually.
  const [custom, setCustom] = useState(false);
  const prices = usePrices();

  // Seed the selection from the applied primary once config lands (useState
  // can't read the async value at mount).
  useEffect(() => {
    if (vm.primary !== undefined && provider === '') {
      setProvider(vm.primary.provider);
      setSlot(vm.primary.key_slot ?? 1);
    }
  }, [vm.primary, provider]);
  useEffect(() => {
    // `custom` empties the field on purpose — never re-seed over it.
    if (vm.primary !== undefined && vm.primary.provider === provider && model === '' && !custom) setModel(vm.primary.model);
  }, [vm.primary, provider, model, custom]);

  if (vm.loading) return <Loader />;
  if (vm.error !== undefined) return <ErrorState description={vm.error} />;
  // No configured provider yet — nothing valid to pick; MainModelsSection's
  // EmptyState right below already points at API Keys.
  // A server you run stays choosable with nothing configured (added on pick).
  const servers = local?.servers ?? [];
  if (vm.providers.length === 0 && servers.length === 0) return null;

  // A configured provider with a non-empty catalog gets a Model <select>;
  // a configured provider with an empty catalog gets a free-text field.
  const active = vm.providers.find((p) => p.name === provider);
  const catalog = active?.models ?? [];
  // The applied model is never dropped from view, even when its server is down.
  const applied = vm.primary?.provider === provider ? vm.primary.model : undefined;
  const modelOptions = applied === undefined || catalog.includes(applied) ? catalog : [applied, ...catalog];
  const named = modelOptions.map(modelName);
  const server = serverFor(servers, provider);
  const serverNote = server === undefined ? undefined : localStatus(server);
  const freeText = custom || (provider !== '' && modelOptions.length === 0);

  const onProvider = (next: string) => {
    const toAdd = next.startsWith(ADD_LOCAL) ? servers.find((x) => ADD_LOCAL + x.kind === next) : undefined;
    if (toAdd !== undefined && local !== undefined) {
      // Added at its default URL (editable under API Keys → Local models);
      // the main model itself stays as it is until Apply.
      void local.use(toAdd, toAdd.baseUrl).then((ok) => {
        if (!ok) return;
        vm.refresh();
        setProvider(toAdd.addAs);
        setModel('');
      });
      return;
    }
    setProvider(next);
    setSlot(1); // another provider's slots — start from its base key
    setCustom(false);
    const opts = vm.providers.find((p) => p.name === next)?.models ?? [];
    // Keep the model when it stays valid. Else none is picked: the first in the
    // list is the dearest, and that is the user's to choose.
    if (!opts.includes(model)) setModel('');
  };

  const onModel = (next: string) => {
    if (next === CUSTOM) {
      setCustom(true);
      setModel('');
      return;
    }
    setModel(next);
  };

  const main = vm.providers.find((p) => p.name === vm.primary?.provider);
  const mainProvider = main === undefined ? vm.primary?.provider : providerName(main);

  const armed =
    model.trim() !== '' &&
    (provider !== (vm.primary?.provider ?? '') ||
      model !== (vm.primary?.model ?? '') ||
      slot !== (vm.primary?.key_slot ?? 1));

  const apply = () => vm.setPrimary(withKeySlot({ provider, model: model.trim() }, slot));

  return (
    <div>
      <div className="flex items-baseline justify-between gap-4 text-xs text-text-tertiary">
        <p>
          {s.currentMain}:{' '}
          {vm.primary !== undefined ? `${mainProvider} · ${modelName(vm.primary.model)}` : s.currentUnknown}
        </p>
        {/* Up here it has room: beside the button "Saved" was cut to "S..",
            and under it, it pushed the page down. */}
        {vm.note !== undefined && <span role="status" className="text-right text-text-secondary">{vm.note}</span>}
      </div>
      {/* One row, matching the fallback rows: Provider · Model · Key · Apply. */}
      <div className="mt-3 flex items-center gap-1.5">
        <SelectField
          label={s.providerLabel}
          value={provider}
          placeholder={s.selectProvider}
          options={[...vm.providers.map((p) => ({ value: p.name, label: providerName(p) })), ...addOptions(servers)]}
          onChange={onProvider}
        />
        {freeText ? (
          <TextInput
            label={s.modelLabel}
            value={model}
            placeholder={s.freeModelPlaceholder}
            onChange={setModel}
            onKeyDown={(e) => {
              if (e.key === 'Enter' && armed) apply();
            }}
          />
        ) : (
          <SelectField
            label={s.modelLabel}
            value={model}
            placeholder={s.selectModel}
            options={[
              ...modelOptions.map((id) => {
                const name = named.filter((n) => n === modelName(id)).length > 1 ? id : modelName(id);
                const price = priceOf(prices, provider, id);
                return { value: id, label: price === undefined ? name : `${name} (${price})` };
              }),
              { value: CUSTOM, label: s.customModel },
            ]}
            onChange={onModel}
          />
        )}
        {provider !== '' && vm.keySlotsFor(provider).length > 1 && (
          <KeyPickerField
            slots={vm.keySlotsFor(provider)}
            value={slot}
            onSelect={setSlot}
            label={keyLabel}
          />
        )}
        <Button size="sm" disabled={!armed} onClick={apply}>
          {s.apply}
        </Button>
      </div>
      {prices[provider] !== undefined && <p className="mt-2 text-xs text-text-tertiary">{s.priceNote}</p>}
      {active?.plan === true && (
        <p className="mt-2 text-xs text-text-secondary">
          {t().settings.plans.using}{' '}
          <button type="button" className="cursor-pointer text-accent-hover underline-offset-2 hover:underline" onClick={() => openExternal(USAGE)}>
            {t().settings.plans.usage}
          </button>
        </p>
      )}
      {serverNote !== undefined && <p className="mt-2 text-xs text-text-secondary">{withCode(serverNote)}</p>}
      {local?.error !== undefined && <ErrorState compact description={local.error} />}
    </div>
  );
}
