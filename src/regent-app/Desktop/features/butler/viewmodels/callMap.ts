// The map of a call: raised as you speak, but only once something you said
// really is a place, so "where's my file" never opens it.
import type { Dispatch, SetStateAction } from 'react';
import { resolvePlaces } from '@/features/butler/data/geocode';
import type { ButlerState } from '@/features/butler/domain/phase';
import { nextPresentation } from '@/features/butler/domain/presentation';

export const callMap = ({ setState, isCancelled, open }: {
  setState: Dispatch<SetStateAction<ButlerState>>;
  isCancelled: () => boolean;
  /** Is it open already? Read before the turn can change the page. */
  open: { readonly current: boolean };
}) => (heard: string): void => {
  void resolvePlaces(heard, open.current).then((places) => {
    if (isCancelled() || places.length === 0) return;
    setState((s) => ({ ...s, presentation: nextPresentation(s.presentation, { type: 'places', places }) }));
  });
};
