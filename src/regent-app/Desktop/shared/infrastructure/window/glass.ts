// The desktop, blurred, behind the App's own window. Only Windows 11 from its
// 2022 update on draws it well: before that a see-through window lags while you
// move it, and Linux has none.
import { Effect, getCurrentWindow } from '@tauri-apps/api/window';
import { isTauri } from '@/shared/infrastructure/rpc/client';

interface Hints {
  readonly userAgentData?: { getHighEntropyValues(names: string[]): Promise<{ platform?: string; platformVersion?: string }> };
}

/** Windows 11 22H2 (build 22621) calls itself platform version 15. */
export function drawsGlass(platform = '', version = ''): boolean {
  return platform === 'Windows' && Number.parseInt(version, 10) >= 15;
}

export async function canGlass(): Promise<boolean> {
  if (!isTauri()) return false;
  const hints = await (navigator as Hints).userAgentData?.getHighEntropyValues(['platform', 'platformVersion']);
  return drawsGlass(hints?.platform, hints?.platformVersion);
}

export async function setGlass(on: boolean): Promise<void> {
  const win = getCurrentWindow();
  await (on ? win.setEffects({ effects: [Effect.Acrylic] }) : win.clearEffects());
}

/** Windows tints the blur by the window's theme, not the page's. `null` follows
 *  the system. */
export async function tintGlass(theme: 'light' | 'dark' | null): Promise<void> {
  await getCurrentWindow().setTheme(theme);
}
