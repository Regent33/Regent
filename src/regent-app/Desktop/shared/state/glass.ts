'use client';
// Frosted glass, when this window can show it and the owner wants it
// (Settings, Appearance). `data-glass="on"` on <html> tells the CSS that the
// desktop really is behind the page (app/tokens.css); until then every panel is solid.
import { canGlass, setGlass, tintGlass } from '@/shared/infrastructure/window/glass';
import { appearance, onAppearance } from '@/shared/state/appearance';
import { createStore, useStore } from '@/shared/state/store';
import { onThemeChange } from '@/shared/state/theme';

const store = createStore({ can: false });

export const useCanGlass = (): boolean => useStore(store, (s) => s.can);

/** The window as light or dark as the page; without a choice, as the system. */
const tint = () => tintGlass((document.documentElement.dataset.theme as 'light' | 'dark' | undefined) ?? null);

/** Call once as the App starts. Returns how to stop following the setting. */
export function initGlass(): () => void {
  let shown = false;
  const follow = async () => {
    const want = appearance().glass;
    if (want === shown) return;
    shown = want;
    // Solid first, so the page is never see-through without the blur.
    if (!want) delete document.documentElement.dataset.glass;
    try {
      if (want) await tint();
      await setGlass(want);
      if (want && shown) document.documentElement.dataset.glass = 'on';
    } catch {
      store.setState({ can: false }); // this window cannot; it stays solid
    }
  };
  let stop = () => {};
  let over = false;
  void canGlass().then((can) => {
    if (!can || over) return;
    store.setState({ can });
    const stops = [onAppearance(() => void follow()), onThemeChange(() => shown && void tint().catch(() => {}))];
    stop = () => stops.forEach((end) => end());
    void follow();
  });
  return () => {
    over = true;
    stop();
  };
}
