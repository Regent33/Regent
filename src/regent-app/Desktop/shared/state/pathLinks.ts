'use client';
// What a chat path link needs from the rest of the app, without importing it:
// the session's workspace (relative paths resolve against it), the folder the
// explorer panel is showing, the explorer's reveal requests, and whether the
// link modifier (Ctrl, or Cmd on macOS) is held. Same tiny store as openFile.ts.
import { openChatPath } from '@/shared/infrastructure/opener';
import type { PathHit } from '@/shared/infrastructure/pathStat';
import { isBesideGesture, isLinkGesture, planActivation } from '@/shared/kernel/pathLinks';
import { createStore, useStore } from '@/shared/state/store';

export interface RevealRequest {
  readonly path: string;
  /** Workspace-relative, `/`-separated. */
  readonly rel: string;
  readonly seq: number;
}

type Gesture = 'open' | 'beside';

interface PathLinkState {
  readonly base: string | undefined;
  readonly explorerRoot: string | undefined;
  readonly reveal: RevealRequest | undefined;
  /** Workspace-relative file for the side panel to open; it clears this. */
  readonly beside: string | undefined;
  readonly held: Gesture | undefined;
}

const store = createStore<PathLinkState>({
  base: undefined,
  explorerRoot: undefined,
  reveal: undefined,
  beside: undefined,
  held: undefined,
});

/** ChatView publishes the session's workspace root. */
export const setLinkBase = (base: string | undefined): void => store.setState({ base });
export const useLinkBase = (): string | undefined => useStore(store, (s) => s.base);

/** The explorer panel publishes its root while it is on screen. */
export const setExplorerRoot = (explorerRoot: string | undefined): void =>
  store.setState({ explorerRoot });
export const useRevealRequest = (): RevealRequest | undefined => useStore(store, (s) => s.reveal);

/** Ctrl+click: open it when that is safe (the shell decides), and redirect to
 * its folder — the explorer when it shows the file, else Explorer/Finder. */
export function activatePath(hit: PathHit): void {
  const plan = planActivation(hit.path, store.getState().explorerRoot);
  const { rel } = plan;
  if (rel !== undefined) {
    store.setState((s) => ({ reveal: { path: hit.path, rel, seq: (s.reveal?.seq ?? 0) + 1 } }));
  }
  openChatPath(hit.path, plan.osReveal);
}

/** Alt+click: ChatView opens the panel, the panel opens the file. */
export const openBeside = (beside: string | undefined): void => store.setState({ beside });
export const useBeside = (): string | undefined => useStore(store, (s) => s.beside);

let listening = false;

function track(e: KeyboardEvent | FocusEvent): void {
  const keys = 'ctrlKey' in e ? e : undefined;
  const held = keys && (isLinkGesture(keys) ? 'open' : isBesideGesture(keys) ? 'beside' : undefined);
  if (store.getState().held !== held) store.setState({ held });
}

/** Which link modifier is down — one window listener, installed on first use. */
export function useModifierHeld(): Gesture | undefined {
  if (!listening && typeof window !== 'undefined') {
    listening = true;
    window.addEventListener('keydown', track, { capture: true });
    window.addEventListener('keyup', track, { capture: true });
    window.addEventListener('blur', track);
  }
  return useStore(store, (s) => s.held);
}
