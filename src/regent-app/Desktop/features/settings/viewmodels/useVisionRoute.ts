'use client';
// One vision route in speech.vision: the vision model (images, video,
// documents, screen reads) or the pointing model (what Butler and Regent
// anywhere point with). Each is a configured provider plus a model, or
// follows: vision follows the main model, pointing follows vision. Apply
// writes the whole speech.vision object, keeping the other route and the rest.
import { useEffect, useState } from 'react';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import { type MainModelsState, providerName } from '@/features/settings/viewmodels/useMainModels';

export type VisionRoute = 'vision' | 'point';
const CUSTOM = '__custom__';

const FIELDS = {
  vision: { provider: 'provider', model: 'model', follow: 'auto', cleared: 'auto' },
  point: { provider: 'point_provider', model: 'point_model', follow: 'same', cleared: '' },
} as const;

type Section = Record<string, unknown>;
const text = (value: unknown) => (typeof value === 'string' ? value.trim() : '');

/** The route as configured: its provider (or the follow choice) and model. */
export function appliedRoute(section: Section, route: VisionRoute) {
  const f = FIELDS[route];
  const provider = text(section[f.provider]);
  const follows = provider === '' || provider === f.follow;
  return { provider: follows ? f.follow : provider, model: follows ? '' : text(section[f.model]) };
}

/** speech.vision with `route` set; the follow choice writes the empty pair. */
export function withRoute(section: Section, route: VisionRoute, provider: string, model: string) {
  const f = FIELDS[route];
  const follows = provider === f.follow;
  return {
    ...section,
    [f.provider]: follows ? f.cleared : provider,
    [f.model]: follows ? '' : model.trim(),
  };
}

export function useVisionRoute(
  cfg: ConfigState,
  vm: MainModelsState,
  route: VisionRoute,
  followLabel: string,
  customLabel: string,
) {
  const raw = cfg.get('speech.vision');
  const section: Section = typeof raw === 'object' && raw !== null ? (raw as Section) : {};
  const applied = appliedRoute(section, route);
  const follow = FIELDS[route].follow;
  const [provider, setProvider] = useState('');
  const [model, setModel] = useState('');
  const [custom, setCustom] = useState(false);

  useEffect(() => {
    if (cfg.loading || provider !== '') return;
    setProvider(applied.provider);
    setModel(applied.model);
  }, [applied.model, applied.provider, cfg.loading, provider]);

  const models = vm.providers.find((entry) => entry.name === provider)?.models ?? [];
  const explicit = provider !== '' && provider !== follow;
  const valid = !explicit || model.trim() !== '';
  const saving = cfg.savingPath === 'speech.vision';
  const dirty =
    provider !== '' && valid && (provider !== applied.provider || model.trim() !== applied.model);

  const providerOptions = [
    { value: follow, label: followLabel },
    ...(explicit && !vm.providers.some((entry) => entry.name === provider)
      ? [{ value: provider, label: provider }]
      : []),
    ...vm.providers.map((entry) => ({ value: entry.name, label: providerName(entry) })),
  ];
  const modelOptions = [
    ...(model !== '' && !models.includes(model) ? [{ value: model, label: model }] : []),
    ...models.map((id) => ({ value: id, label: id })),
    { value: CUSTOM, label: customLabel },
  ];

  const selectProvider = (next: string) => {
    setProvider(next);
    setCustom(false);
    const options = vm.providers.find((entry) => entry.name === next)?.models ?? [];
    if (next === follow || options.length === 0) setModel('');
    else if (!options.includes(model)) setModel(options[0]);
  };
  const selectModel = (next: string) => {
    setCustom(next === CUSTOM);
    setModel(next === CUSTOM ? '' : next);
  };
  const apply = () => cfg.set('speech.vision', withRoute(section, route, provider, model));

  return {
    provider,
    model,
    explicit,
    freeText: explicit && (custom || models.length === 0),
    dirty,
    saving,
    providerOptions,
    modelOptions,
    selectProvider,
    selectModel,
    setModel,
    apply,
  };
}
