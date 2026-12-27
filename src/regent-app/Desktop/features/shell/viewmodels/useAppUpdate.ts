'use client';
// The update card's steps. A download goes on while the card is closed; Setup
// opens only from the 'ready' step, on a click of its own.
import { useState } from 'react';
import { cancelSetup, downloadSetup, openSetup } from '@/features/shell/data/setupFile';
import { t } from '@/shared/i18n/t';

export type UpdateProblem = keyof ReturnType<typeof t>['appUpdate']['problems'];

export type Step =
  | { readonly at: 'offer' }
  | { readonly at: 'downloading'; readonly percent: number }
  | { readonly at: 'ready'; readonly version: string }
  | { readonly at: 'opening' }
  | { readonly at: 'failed'; readonly problem: UpdateProblem };

type SetStep = (next: (was: Step) => Step) => void;

function afterFailure(cause: unknown): Step {
  if (cause === 'cancelled') return { at: 'offer' };
  const known = typeof cause === 'string' && Object.hasOwn(t().appUpdate.problems, cause);
  return { at: 'failed', problem: known ? (cause as UpdateProblem) : 'network' };
}

export async function runDownload(set: SetStep, download = downloadSetup): Promise<void> {
  set(() => ({ at: 'downloading', percent: 0 }));
  try {
    const version = await download((percent) =>
      set((was) => (was.at === 'downloading' ? { at: 'downloading', percent } : was)),
    );
    set(() => ({ at: 'ready', version }));
  } catch (cause) {
    set(() => afterFailure(cause));
  }
}

export async function runOpen(set: SetStep, open = openSetup): Promise<void> {
  set(() => ({ at: 'opening' }));
  try {
    await open();
  } catch (cause) {
    set(() => afterFailure(cause));
  }
}

export function useAppUpdate() {
  const [step, setStep] = useState<Step>({ at: 'offer' });
  return {
    step,
    download: () => void runDownload(setStep),
    cancel: cancelSetup,
    open: () => void runOpen(setStep),
  };
}
