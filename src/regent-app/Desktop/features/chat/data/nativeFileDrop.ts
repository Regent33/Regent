import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { NativeDrop } from './fileDrop';

export const nativeFileDrop = {
  listen: (handler: (event: NativeDrop) => void) =>
    getCurrentWindow().listen<NativeDrop>('chat-file-drop', ({ payload }) => handler(payload)),
  read: async (path: string): Promise<File> => {
    // Rust authorizes only paths received from the OS drop callback, once.
    const bytes = await invoke<ArrayBuffer>('read_dropped_file', { path });
    const name = path.split(/[\\/]/).pop() ?? 'attachment';
    return new File([bytes], name);
  },
};
