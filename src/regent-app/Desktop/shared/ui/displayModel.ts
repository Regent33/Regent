import { t } from '@/shared/i18n/t';

// Compacts a routed model id for DISPLAY only. The canonical id the deacon
// keeps is `<provider>/<model id>`, and some hosts' own model ids start with
// the provider's name (NVIDIA NIM serves `nvidia/nemotron-…`), which reads
// `nvidia/nvidia/nemotron-…`. The id stays whole for routing; what is shown
// names the provider once. Mirrors regent-cli's shared/ui/displayModel.ts.
export function displayModel(model: string): string {
  const [provider, vendor, ...rest] = model.split('/');
  if (provider && vendor === provider && rest.length > 0) {
    return [provider, ...rest].join('/');
  }
  return model;
}

/** Who runs it: the provider's name, and whatever else its host puts there. */
export function modelFrom(id: string): string | undefined {
  const from = displayModel(id).split('/').slice(0, -1).join('/');
  // Signed in to, so it goes by the plan's name.
  return from === 'chatgpt' ? t().settings.plans.name : from || undefined;
}

export { modelName } from '../../../../shared/contracts/modelName';
