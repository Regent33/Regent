'use client';
// Butler's camera button state for the call bar. `attach(stream)` is called by
// the call once it has its stream; it returns the cleanup. Before that, a click
// still counts: it flips the remembered choice and the button shows it, and the
// camera follows the choice the moment the call is attached.
import { type Dispatch, type SetStateAction, useCallback, useRef, useState } from 'react';
import {
  type ButlerCamera,
  type CameraSnapshot,
  createButlerCamera,
  flipButlerCamera,
  getButlerCamera,
} from '@/features/butler/data/butlerCamera';

export type CameraView = CameraSnapshot;

/** The click before the call is attached: flip the remembered choice. */
export function flipBeforeAttach(setCamera: Dispatch<SetStateAction<CameraView>>): void {
  const next = flipButlerCamera(); // outside the updater: React may call that twice
  setCamera((v) => ({ ...v, state: next ? 'on' : 'off' }));
}

export function useCameraControl() {
  const [camera, setCamera] = useState<CameraView>(() => ({
    state: getButlerCamera() ? 'on' : 'off',
    device: '',
    busy: false,
  }));
  const ref = useRef<ButlerCamera | null>(null);

  const attach = useCallback((stream: MediaStream) => {
    const cam = createButlerCamera(stream, setCamera, undefined, getButlerCamera());
    ref.current = cam;
    return () => {
      cam.dispose();
      if (ref.current === cam) ref.current = null;
    };
  }, []);
  const toggle = useCallback(() => {
    if (ref.current) ref.current.toggle();
    else flipBeforeAttach(setCamera);
  }, []);

  return { camera, attach, toggle };
}
