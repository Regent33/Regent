// Native-window seam. Presentation never imports @tauri-apps/api directly —
// the Titlebar calls these; outside the desktop shell every call is a no-op
// and `available()` lets the UI hide the controls entirely.
import { getCurrentWindow } from '@tauri-apps/api/window';
import { isTauri } from '@/shared/infrastructure/rpc/client';

/** On a Mac the system draws the frame, with its three buttons at the left
 * (src-tauri/tauri.macos.conf.json); app/mac.css makes room for them. */
export const hasMacFrame = (): boolean => isTauri() && /Mac/.test(navigator.userAgent);

export const windowControls = {
  /** Whether the App has to draw the buttons itself. */
  available: (): boolean => isTauri() && !hasMacFrame(),
  minimize: (): void => {
    if (isTauri()) void getCurrentWindow().minimize();
  },
  toggleMaximize: (): void => {
    if (isTauri()) void getCurrentWindow().toggleMaximize();
  },
  fullScreen: (on: boolean): void => {
    if (isTauri()) void getCurrentWindow().setFullscreen(on);
  },
  close: (): void => {
    if (isTauri()) void getCurrentWindow().close();
  },
  /** Closes without asking again: the guard below already asked. */
  destroy: (): void => {
    if (isTauri()) void getCurrentWindow().destroy();
  },
  /** Runs `shouldHold` on every close (titlebar button, Alt+F4, taskbar);
   * `true` keeps the window open. Resolves to the unsubscribe function. */
  guardClose: async (shouldHold: () => boolean): Promise<() => void> => {
    if (!isTauri()) return () => {};
    return getCurrentWindow().onCloseRequested((event) => {
      if (shouldHold()) event.preventDefault();
    });
  },
};
