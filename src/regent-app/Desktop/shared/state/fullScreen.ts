'use client';
// Full screen: the App covers the taskbar too and the menu makes room (it can be
// opened again there). The same button, or F11, puts everything back.
import { windowControls } from '@/shared/infrastructure/window/controls';
import { railInFull } from '@/shared/state/rail';
import { createStore, useStore } from '@/shared/state/store';

const store = createStore({ on: false });

export function toggleFullScreen(): void {
  const on = !store.getState().on;
  store.setState({ on });
  railInFull(on);
  windowControls.fullScreen(on);
}

/** For a picture or a player that fills the screen by itself: after it the window is as it was. */
export const fillScreen = (on: boolean): void => windowControls.fullScreen(on || store.getState().on);

export function useAppFull(): boolean {
  return useStore(store, (s) => s.on);
}
