'use client';
// The form of one profile: a new one, or one to change. Its picture and its name
// are kept together, on Save.
import { useState } from 'react';
import { usePictureDraft } from '@/features/settings/viewmodels/usePictureDraft';
import { asName } from '../domain/deck';
import type { ProfilesState } from './useProfiles';
import { personName } from '@/shared/ui/personName';

export function useProfileForm(name: string | undefined, vm: ProfilesState, onClose: () => void) {
  /** Who it is in the engine by now: a save that got halfway goes on from there. */
  const [is, setIs] = useState(name);
  const [typed, setTyped] = useState(personName(name ?? ''));
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string>();
  const picture = usePictureDraft('profile', name);
  const wanted = asName(typed);

  const run = async (change: () => Promise<string | undefined>) => {
    setBusy(true);
    const wrong = await change();
    setBusy(false);
    setProblem(wrong);
    if (wrong === undefined) onClose();
  };
  return {
    typed,
    setTyped,
    wanted,
    busy,
    problem,
    picture,
    ready: !busy && wanted !== '' && (wanted !== is || picture.changed),
    save: () =>
      run(async () => {
        if (wanted !== is) {
          const wrong = is === undefined ? await vm.create(wanted) : await vm.rename(is, wanted);
          if (wrong !== undefined) return wrong;
          setIs(wanted);
        }
        const wrong = await picture.commit(wanted);
        // You made it to talk to it.
        if (wrong === undefined && name === undefined) await vm.switchTo(wanted);
        return wrong;
      }),
    remove: () => run(() => vm.remove(is ?? '')),
  };
}
