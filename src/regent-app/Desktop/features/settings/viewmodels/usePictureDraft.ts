'use client';
// The picture in a form: what is kept, or what was just picked instead. It is
// kept when the form is saved, because a new one has no name until then.
import { useEffect, useState } from 'react';
import { type Owner, setPicture, usePicture } from '@/shared/state/agentLooks';
import type { Picture } from '@/shared/ui/shades/characters';

/** `name`: who it is now, or nothing for somebody new. */
export function usePictureDraft(owner: Owner, name: string | undefined) {
  const kept = usePicture(owner, name ?? '');
  /** `null`: taken away; `undefined`: untouched. */
  const [draft, setDraft] = useState<Picture | null>();
  useEffect(() => setDraft(undefined), [owner, name]);
  return {
    picked: draft === undefined ? kept : (draft ?? undefined),
    changed: draft !== undefined,
    pick: setDraft,
    /** Keeps it under the name the form was saved with. Says what went wrong. */
    commit: async (savedAs: string): Promise<string | undefined> => {
      if (draft === undefined) return undefined;
      const problem = await setPicture(owner, savedAs, draft);
      if (problem === undefined) setDraft(undefined);
      return problem;
    },
  };
}
export type PictureDraft = ReturnType<typeof usePictureDraft>;
