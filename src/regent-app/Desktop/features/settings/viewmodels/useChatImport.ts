'use client';
// Settings, Chat: old chats from Claude Code and Codex (`import.*`). The state
// lives outside the page, because a copy goes on when Settings is closed.
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { createStore, useStore } from '@/shared/state/store';
import { type Listing, type Report, type ToolId, toListing, toReport } from '@/features/settings/domain/chatImport';
import { refreshSessions } from '@/features/shell/viewmodels/useSessions';

export interface ImportState {
  readonly step: 'closed' | 'looking' | 'choosing' | 'copying' | 'copied' | 'undoing' | 'undone';
  readonly tool: ToolId;
  readonly listing: Listing;
  readonly progress: { readonly done: number; readonly total: number };
  readonly report?: Report;
  readonly undone?: { readonly removed: number; readonly kept: number };
  readonly error?: string;
}

export interface ChatImport extends ImportState {
  readonly look: (tool: ToolId) => void;
  readonly copy: (ids: readonly string[]) => void;
  readonly undo: () => void;
  readonly close: () => void;
}

const NOTHING: Listing = { chats: [], leftOut: [], undo: 0 };
const CLOSED: ImportState = {
  step: 'closed', tool: 'claude-code', listing: NOTHING, progress: { done: 0, total: 0 },
  report: undefined, undone: undefined, error: undefined,
};
const store = createStore<ImportState>(CLOSED);
let listening = false;

function listen(): void {
  if (listening) return;
  listening = true;
  subscribe({ method: 'import.progress' }, ({ params }) => {
    const { done, total } = params;
    if (typeof done === 'number' && typeof total === 'number') store.setState({ progress: { done, total } });
  });
}

const look = (tool: ToolId): void => {
  store.setState({ ...CLOSED, step: 'looking', tool });
  void deaconRequest('import.list', { tool }).then((result) => {
    // The other tool was asked for meanwhile, or the page was closed.
    const now = store.getState();
    if (now.step !== 'looking' || now.tool !== tool) return;
    if (result.ok) store.setState({ step: 'choosing', listing: toListing(result.value) });
    else store.setState({ step: 'closed', error: result.error.message });
  });
};

const copy = (ids: readonly string[]): void => {
  listen();
  const { tool } = store.getState();
  store.setState({ step: 'copying', progress: { done: 0, total: ids.length }, error: undefined });
  void deaconRequest('import.start', { tool, ids }).then((result) => {
    if (result.ok) store.setState({ step: 'copied', report: toReport(result.value) });
    else store.setState({ step: 'choosing', error: result.error.message });
    refreshSessions();
  });
};

const undo = (): void => {
  const { tool, step } = store.getState();
  store.setState({ step: 'undoing', error: undefined });
  void deaconRequest<{ removed: number; kept: number }>('import.undo', { tool }).then((result) => {
    if (result.ok) store.setState({ step: 'undone', undone: result.value });
    else store.setState({ step, error: result.error.message });
    refreshSessions();
  });
};

const close = (): void => store.setState(CLOSED);

export function useChatImport(): ChatImport {
  const state = useStore(store, (s) => s);
  return { ...state, look, copy, undo, close };
}
