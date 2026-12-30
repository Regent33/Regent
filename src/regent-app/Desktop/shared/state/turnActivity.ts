import type { DeaconEvent } from '@/shared/infrastructure/rpc/client';
import { type Store, createStore, useStore } from '@/shared/state/store';

export type TurnActivity = 'idle' | 'running' | 'done';

interface TurnState {
  readonly turns: Readonly<Record<string, TurnActivity>>;
}

const store: Store<TurnState> = createStore<TurnState>({ turns: {} });

/** When each chat's turn began: the clock goes on while another page is open. */
const began = new Map<string, number>();
export const turnBegan = (sessionId: string | undefined): number => began.get(sessionId ?? '') ?? Date.now();

export interface TurnUpdate {
  readonly activity: TurnActivity;
  readonly error: string | null;
}

/** Persistent turn-state projection from the global deacon event stream. */
export function turnUpdate(event: DeaconEvent): TurnUpdate | undefined {
  switch (event.method) {
    case 'turn.started':
    case 'tool.start':
    case 'message.delta':
      return { activity: 'running', error: null };
    case 'turn.complete': {
      const error = event.params.error;
      return {
        activity: 'done',
        error: typeof error === 'string' && error !== '' ? error : null,
      };
    }
    // Deliberate: Stop, or a barge-in. The backend still sends its "core:
    // interrupted" reason, and carrying it here surfaced it as a red error on
    // the turn the person had just chosen to cancel — and again in the status
    // bar's last-error slice. The turn is simply done.
    case 'turn.interrupted':
      return { activity: 'done', error: null };
    default:
      return undefined;
  }
}

/** Apply one session-scoped event to the process-lifetime turn slice. */
export function applyTurnEvent(event: DeaconEvent, sessionId: string | undefined): TurnUpdate | undefined {
  const update = turnUpdate(event);
  if (sessionId === undefined || update === undefined) return update;

  const { turns } = store.getState();
  // message.delta is high-volume; once running, identical deltas must not wake
  // every useSyncExternalStore subscriber for every token.
  if (turns[sessionId] !== update.activity) {
    if (update.activity === 'running') began.set(sessionId, Date.now());
    store.setState({ turns: { ...turns, [sessionId]: update.activity } });
  }
  return update;
}

export const useStoredTurnActivity = (sessionId: string | undefined): TurnActivity =>
  useStore(store, (state) =>
    sessionId === undefined ? 'idle' : (state.turns[sessionId] ?? 'idle'),
  );
