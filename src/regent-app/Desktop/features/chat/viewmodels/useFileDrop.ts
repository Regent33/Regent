'use client';
import { useEffect, useRef, useState } from 'react';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import { watchFileDrop } from '../data/fileDrop';
import { nativeFileDrop } from '../data/nativeFileDrop';

export function useFileDrop(
  onFiles: (files: readonly File[]) => void,
  enabled: boolean,
  onError: (error: string) => void,
) {
  const [dragging, setDragging] = useState(false);
  const [reading, setReading] = useState(false);
  const latest = useRef({ onFiles, enabled, onError });
  useEffect(() => {
    latest.current = { onFiles, enabled, onError };
  }, [onFiles, enabled, onError]);
  useEffect(
    () =>
      watchFileDrop(
        window,
        {
          enabled: () => latest.current.enabled,
          onFiles: (files) => latest.current.onFiles(files),
          onError: (error) => latest.current.onError(error),
          onDragging: setDragging,
          onReading: setReading,
        },
        isTauri() ? nativeFileDrop : undefined,
      ),
    [],
  );
  return { dragging: enabled && dragging, reading };
}
