'use client';
// Status-bar state: the main model.
import { t } from '@/shared/i18n/t';
import { refreshMainModel, unchosen, useMainModel } from '@/shared/state/mainModel';
import { displayModel } from '@/shared/ui/displayModel';

export interface StatusState {
  readonly model?: string;
  /** Asks again: after a successful model.set, so the label is right at once. */
  readonly refreshModel: () => void;
}

export function useStatus(): StatusState {
  const main = useMainModel();
  // Shown names the provider once (never `nvidia/nvidia/…`); the deacon keeps
  // the whole id for routing.
  const named = main.model === undefined ? undefined : displayModel(main.model);
  return {
    model: unchosen(main) ? t().needsModel.choose : named,
    refreshModel: () => void refreshMainModel(),
  };
}
