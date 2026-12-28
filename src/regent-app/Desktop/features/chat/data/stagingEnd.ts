// Ends one message's "uploading" state, once, whichever way its send ends.
// `failed` names no message, so every path that gives up says which message's
// pictures it was carrying instead of the reducer guessing the newest one.
import type { Dispatch } from 'react';
import type { ChatEvent } from '@/shared/kernel/transcript';

export function createStagingEnd(names: readonly string[], dispatch: Dispatch<ChatEvent>) {
  let ended = false;
  /** With `paths` the attachments become the staged files; without, they keep their names. */
  return (paths?: readonly string[]): void => {
    if (ended || names.length === 0) return;
    ended = true;
    dispatch({ type: 'staged', names, ...(paths === undefined ? {} : { paths }) });
  };
}
