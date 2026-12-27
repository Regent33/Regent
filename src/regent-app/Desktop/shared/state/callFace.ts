'use client';
// Butler's character, Regent or Ruth: whose face you see on a call and whose voice you hear. The
// two always belong together. Pick the face and the voice follows; pick another
// voice and the face does. The engine knows whether a voice is a woman's or a
// man's; its last answer is kept, so the right face is there before the call's
// first dot.
import { useEffect } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { createStore, useStore } from '@/shared/state/store';
import type { Who } from '@/shared/ui/dots/portrait';

const KEY = 'regent.voiceIs';

/** Regent's voice is a man's until another one is picked. */
function last(): Who {
  try {
    return localStorage.getItem(KEY) === 'her' ? 'her' : 'him';
  } catch {
    return 'him';
  }
}

const store = createStore<{ who: Who }>({ who: last() });

function show(who: Who): void {
  store.setState({ who });
  try {
    localStorage.setItem(KEY, who);
  } catch {
    /* asked again next time */
  }
}

/** Asks again whose voice it is: when a call opens, and after a voice is picked. */
export async function askVoice(): Promise<void> {
  const answer = await deaconRequest<{ gender?: string }>('voice.gender', {});
  if (!answer.ok || (answer.value.gender !== 'male' && answer.value.gender !== 'female')) return;
  show(answer.value.gender === 'male' ? 'him' : 'her');
}

/** The character was picked: the face is there at once, and the voice follows
 * from the next sentence. Says why when no such voice could be found. */
export async function pickCharacter(who: Who): Promise<string | undefined> {
  show(who);
  const set = await deaconRequest('voice.gender_set', { gender: who === 'her' ? 'female' : 'male' });
  if (set.ok) return undefined;
  await askVoice();
  return set.error.message;
}

/** Whom one calls: "Hey Ruth" opens her, and only her. */
export const calledRuth = (): boolean => store.getState().who === 'her';

export function useCallFace(): Who {
  const who = useStore(store, (s) => s.who);
  useEffect(() => void askVoice(), []);
  return who;
}
