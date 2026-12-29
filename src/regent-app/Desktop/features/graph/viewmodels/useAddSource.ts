'use client';
// Adding a file or web page to the Library: read it here, say what the model
// would cost, and only after a yes let the model write pages about it.
import { useCallback, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { pickFile, watchDrops } from '@/features/graph/data/libraryDrop';
import { cleanFrom, shortName, toAdded, toOffer, type Added, type Price } from '@/features/graph/domain/library';

export type AddStep =
  | { readonly at: 'ask'; readonly note?: string; readonly error?: string }
  | { readonly at: 'checking'; readonly name: string }
  | { readonly at: 'offer'; readonly from: string; readonly price: Price }
  | { readonly at: 'adding'; readonly name: string };

export interface AddSource {
  readonly step: AddStep;
  readonly dragging: boolean;
  readonly check: (from: string) => void;
  readonly choose: () => void;
  readonly confirm: () => void;
  readonly cancel: () => void;
}

/** `on` is false on the memories: a file dropped there is not for the Library. */
export function useAddSource(on: boolean, onAdded: (added: Added) => void): AddSource {
  const s = t().graph.library.add;
  const [step, setStep] = useState<AddStep>({ at: 'ask' });
  const [dragging, setDragging] = useState(false);
  // Cancelled or asked anew: the answer to the earlier question is dropped.
  const asked = useRef(0);

  const check = async (typed: string) => {
    const from = cleanFrom(typed);
    if (from === '') return;
    const mine = ++asked.current;
    setStep({ at: 'checking', name: shortName(from) });
    const result = await deaconRequest('library.add', { path: from });
    if (mine !== asked.current) return;
    if (!result.ok) return setStep({ at: 'ask', error: result.error.message });
    const offer = toOffer(result.value);
    setStep('already' in offer ? { at: 'ask', note: s.already(offer.already) } : { at: 'offer', from, price: offer.price });
  };

  const confirm = async () => {
    if (step.at !== 'offer') return;
    setStep({ at: 'adding', name: step.price.name });
    const result = await deaconRequest('library.add', { path: step.from, yes: true });
    if (!result.ok) return setStep({ at: 'ask', error: result.error.message });
    const added = toAdded(result.value);
    setStep({ at: 'ask', note: s.added(added.source, added.pages.length) });
    onAdded(added);
  };

  const dropped = (paths: string[]) => {
    if (step.at === 'adding') return;
    if (paths.length > 1) return setStep({ at: 'ask', error: s.one });
    void check(paths[0]);
  };
  const drop = useRef(dropped);
  drop.current = dropped;
  useEffect(() => {
    if (!on) return;
    return watchDrops(setDragging, (paths) => drop.current(paths));
  }, [on]);

  return {
    step,
    dragging: on && dragging,
    check: (from) => void check(from),
    choose: () => {
      void pickFile(s.fileTypes).then((from) => {
        if (from !== undefined) void check(from);
      });
    },
    confirm: () => void confirm(),
    cancel: useCallback(() => {
      asked.current += 1;
      setStep({ at: 'ask' });
    }, []),
  };
}
