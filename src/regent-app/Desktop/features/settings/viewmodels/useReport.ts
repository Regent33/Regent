'use client';
// Settings, About: write the report file (src-tauri/src/diagnostics.rs) and
// show it in its folder. The file stays on this computer.
import { useCallback, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { revealInFolder } from '@/shared/infrastructure/opener';

export interface ReportState {
  readonly saving: boolean;
  readonly path?: string;
  readonly error?: string;
  readonly save: () => void;
  readonly show: () => void;
}

export function useReport(): ReportState {
  const [state, setState] = useState<Pick<ReportState, 'saving' | 'path' | 'error'>>({ saving: false });

  const save = useCallback(() => {
    setState({ saving: true });
    invoke<string>('save_report').then(
      (path) => {
        setState({ saving: false, path });
        revealInFolder(path);
      },
      (cause: unknown) => setState({ saving: false, error: String(cause) }),
    );
  }, []);

  const { path } = state;
  const show = useCallback(() => {
    if (path !== undefined) revealInFolder(path);
  }, [path]);

  return { ...state, save, show };
}
