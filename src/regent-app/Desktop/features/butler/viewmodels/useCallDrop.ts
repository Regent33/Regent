'use client';
// Giving Regent a picture on a call without a button: drop it anywhere on the
// page, or paste it (Ctrl + V) wherever the keyboard is.
import { useEffect } from 'react';
import { addCallFiles, fileProblem, forgetCallFiles } from '@/features/butler/data/callFiles';
import { pasteFiles } from '@/features/chat/data/clipboardFiles';
import { useFileDrop } from '@/features/chat/viewmodels/useFileDrop';

/** `on`: the call has begun, and its model can be given files. */
export function useCallDrop(on: boolean): { readonly dragging: boolean } {
  const { dragging } = useFileDrop(addCallFiles, on, fileProblem);
  useEffect(() => {
    if (!on) return;
    const paste = (event: ClipboardEvent) => {
      const { clipboardData } = event;
      if (clipboardData === null) return;
      const taken = { clipboardData, preventDefault: () => event.preventDefault() };
      void pasteFiles(taken, addCallFiles, fileProblem).catch((e) => fileProblem(String(e)));
    };
    window.addEventListener('paste', paste);
    return () => window.removeEventListener('paste', paste);
  }, [on]);
  useEffect(() => forgetCallFiles, []);
  return { dragging };
}
