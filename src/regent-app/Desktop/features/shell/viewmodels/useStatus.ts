'use client';
// Status-bar state: the main model and the context-usage percent (from the
// deacon bus, once a turn reports it).
import { t } from '@/shared/i18n/t';
import { useContextPercent } from '@/shared/state/deaconBus';
import { useActiveSession } from '@/shared/state/activeSession';
import { refreshMainModel, unchosen, useMainModel } from '@/shared/state/mainModel';
import { displayModel } from '@/shared/ui/displayModel';

export interface StatusState {
  readonly model?: string;
  readonly contextPercent?: number;
  /** Asks again: after a successful model.set, so the label is right at once. */
  readonly refreshModel: () => void;
}

export function useStatus(): StatusState {
  const main = useMainModel();
  const contextPercent = useContextPercent(useActiveSession());
  // Shown names the provider once (never `nvidia/nvidia/…`); the deacon keeps
  // the whole id for routing.
  const named = main.model === undefined ? undefined : displayModel(main.model);
  return {
    model: unchosen(main) ? t().needsModel.choose : named,
    contextPercent,
    refreshModel: () => void refreshMainModel(),
  };
}
