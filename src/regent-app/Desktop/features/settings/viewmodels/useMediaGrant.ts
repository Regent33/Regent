'use client';
// The "Enable microphone / camera" step both device pickers share. A failed
// grant used to be swallowed ("leave the enable prompt"), so the button did
// nothing, said nothing, and offered no way out. Now the failure is named
// (blocked / missing / busy), and a block comes with the one settings page
// that fixes it.
import { useCallback, useState } from 'react';
import { type MediaFailure, type MediaKind, mediaFailure } from '@/shared/infrastructure/mediaAccess';

export function useMediaGrant(kind: MediaKind, onGranted: () => Promise<void>) {
  const [problem, setProblem] = useState<MediaFailure>();

  const grant = useCallback(async () => {
    try {
      const stream = await navigator.mediaDevices.getUserMedia(
        kind === 'camera' ? { video: true } : { audio: true },
      );
      for (const track of stream.getTracks()) track.stop();
      setProblem(undefined);
      await onGranted();
    } catch (cause) {
      setProblem(mediaFailure(cause));
    }
  }, [kind, onGranted]);

  return { problem, grant };
}
