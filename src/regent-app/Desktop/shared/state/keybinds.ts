// Static reference map for the shell's keyboard shortcuts — data only, no
// wiring. It exists so KeybindPanel has one place to render from; it does
// NOT centralize the actual key listeners (each stays where its feature
// already owns it: usePalette.ts for Ctrl/⌘K, useOverlayEsc for Esc, Shell.tsx
// for "?", Ctrl/⌘+N and Ctrl/⌘+B, useChatFind.ts for Ctrl/⌘+F,
// useSessionSwitcher.ts for Ctrl+Tab).
export interface Keybind {
  readonly action: 'palette' | 'newSession' | 'rail' | 'fullScreen' | 'switchChat' | 'findInChat' | 'closeOverlay' | 'keybinds';
  readonly combo: string;
}

export const KEYBINDS: readonly Keybind[] = [
  { action: 'palette', combo: 'Ctrl/⌘ K' },
  { action: 'newSession', combo: 'Ctrl/⌘ N' },
  { action: 'rail', combo: 'Ctrl/⌘ B' },
  { action: 'fullScreen', combo: 'F11' },
  { action: 'switchChat', combo: 'Ctrl Tab' },
  { action: 'findInChat', combo: 'Ctrl/⌘ F' },
  { action: 'closeOverlay', combo: 'Esc' },
  { action: 'keybinds', combo: 'Shift ?' },
];
