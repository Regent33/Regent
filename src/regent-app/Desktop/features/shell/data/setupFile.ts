// Regent Setup, through the shell (src-tauri/src/update). The page only says
// what to do: it never names an address, a file or a version.
import { Channel, invoke } from '@tauri-apps/api/core';

/** Downloads and checks Setup; resolves to its version. */
export function downloadSetup(onPercent: (percent: number) => void): Promise<string> {
  const percent = new Channel<number>();
  percent.onmessage = onPercent;
  return invoke<string>('update_download', { percent });
}

export const cancelSetup = (): void => void invoke('update_cancel');

/** Opens the checked Setup and closes this app. */
export const openSetup = (): Promise<void> => invoke<void>('update_open');
