import { useCallback, useEffect, useRef, useState } from 'react';
import { watchEverywhereMic } from '@/shared/infrastructure/voice/micHandoff';
import type { CallLoopController } from '@/features/butler/data/callTypes';

interface Call {
  readonly loop: Pick<CallLoopController, 'setMuted'> | null;
  readonly track: { enabled: boolean } | null;
  readonly setQuiet: ((on: boolean) => void) | null;
}

/** While Everywhere has the mic Butler neither hears nor talks, so the two
 * never answer each other. Its turn goes on, and the reply shows on screen:
 * ending the turn lost the answer to a card that was still up. */
export function applyMic({ loop, track, setQuiet }: Call, by: { muted: boolean; borrowed: boolean }): void {
  const deaf = by.muted || by.borrowed;
  if (track) track.enabled = !deaf;
  loop?.setMuted(deaf);
  setQuiet?.(by.borrowed);
}

export function useButlerMic() {
  const loopRef = useRef<CallLoopController | null>(null);
  const audioTrackRef = useRef<MediaStreamTrack | null>(null);
  const setQuietRef = useRef<Call['setQuiet']>(null);
  const manual = useRef(false);
  const borrowed = useRef(false);
  const [micMuted, setMicMuted] = useState(false);
  const [everywhereActive, setEverywhereActive] = useState(false);

  const syncMic = useCallback(() => applyMic(
    { loop: loopRef.current, track: audioTrackRef.current, setQuiet: setQuietRef.current },
    { muted: manual.current, borrowed: borrowed.current },
  ), []);

  useEffect(() => watchEverywhereMic((active) => {
    borrowed.current = active;
    syncMic();
    setEverywhereActive(active);
  }), [syncMic]);

  const toggleMic = useCallback(() => {
    manual.current = !manual.current;
    setMicMuted(manual.current);
    syncMic();
  }, [syncMic]);
  return { loopRef, audioTrackRef, setQuietRef, micMuted, toggleMic, everywhereActive, syncMic };
}
