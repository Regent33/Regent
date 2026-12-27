// The overlay window is shared: Butler Point's arrow and Regent anywhere's
// pill both draw in it. The shell shows it; the page hides it only once
// nothing is using it, so the arrow fading never takes the pill with it.
import { getCurrentWindow } from '@tauri-apps/api/window';

const users = new Set<string>();

export function holdWindow(user: string): void {
  users.add(user);
}

export function releaseWindow(user: string, hide = () => getCurrentWindow().hide()): void {
  users.delete(user);
  if (users.size === 0) void hide().catch(() => undefined);
}
