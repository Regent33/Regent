// How the composer's model pill and its menu name a model. Both go through
// displayModel first, so the provider is named once (never nvidia/nvidia/…).
import { modelFrom, modelName } from '@/shared/ui/displayModel';

/** Its name, cut to the pill's room. */
export function shortLabel(id: string): string {
  const name = modelName(id);
  return name.length > 20 ? `${name.slice(0, 18).trimEnd()}…` : name;
}

/** A menu row: the model name, and the provider (path) it comes from. */
export function menuLabels(id: string): { label: string; provider?: string } {
  const provider = modelFrom(id);
  return provider === undefined ? { label: modelName(id) } : { label: modelName(id), provider };
}
