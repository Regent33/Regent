'use client';
// Session list + mutations over `session.list` (singular namespace), held in
// ONE module-level store shared by every consumer (rail, titlebar menu,
// messaging, settings/Archived). One fetch serves them all, and an optimistic
// mutation from any surface reflects everywhere instantly — per-component
// copies used to fetch 1000 rows each and drift apart. Mutations
// (rename/pin/archive/delete) optimistic-update the store, then refetch on a
// failed response — same pattern as useCronJobs.
import { useEffect } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { createStore, useStore } from '@/shared/state/store';
import type { SessionRow } from '@/features/shell/domain/sessionList';

// Background/agent-internal session sources are NOT user chats — the memory
// curator ("review"), cron, and board runs pack a whole transcript into one
// message and would render as a non-conversational blob. Keep them out of the
// rail (they still exist in the store; this is a display filter).
// `background`/`code`/`explore`/`delegate`/`kanban` are sessions the AGENT
// opens for itself mid-turn (a background_task job, a code_task run, a scout).
// Listed, they read as "Regent started a chat with itself" the moment you ask
// for anything substantial — which is exactly what a user reported seeing.
const INTERNAL_SOURCES = new Set([
  'review',
  'curator',
  'cron',
  'board',
  'background',
  'code',
  'explore',
  'delegate',
  'kanban',
]);

export type { SessionRow };

export interface SessionsState {
  readonly sessions: readonly SessionRow[];
  readonly loading: boolean;
  readonly error?: string;
  readonly rename: (id: string, title: string) => void;
  readonly togglePin: (id: string) => void;
  readonly toggleArchive: (id: string) => void;
  readonly remove: (id: string) => void;
}

function toRow(value: unknown): SessionRow | undefined {
  if (typeof value !== 'object' || value === null) return undefined;
  const v = value as Record<string, unknown>;
  const id = typeof v.session_id === 'string' ? v.session_id : typeof v.id === 'string' ? v.id : undefined;
  if (id === undefined) return undefined;
  return {
    id,
    source: typeof v.source === 'string' ? v.source : undefined,
    model: typeof v.model === 'string' ? v.model : undefined,
    messageCount: typeof v.message_count === 'number' ? v.message_count : undefined,
    title: typeof v.title === 'string' && v.title !== '' ? v.title : undefined,
    pinned: v.pinned === true,
    archived: v.archived === true,
    startedAt:
      typeof v.started_at === 'string'
        ? v.started_at
        : typeof v.started_at === 'number'
          ? String(v.started_at)
          : undefined,
    lastActivityAt:
      typeof v.last_activity_at === 'string'
        ? v.last_activity_at
        : typeof v.last_activity_at === 'number'
          ? String(v.last_activity_at)
          : undefined,
  };
}

interface SessionsSlice {
  readonly sessions: readonly SessionRow[];
  readonly loading: boolean;
  readonly error?: string;
}

// Initial state must be environment-independent: the static prerender and the
// first client render inside Tauri have to produce identical HTML (hydration).
// The shell check happens on first use, never at module init.
const store = createStore<SessionsSlice>({ sessions: [], loading: true });
const ELSEWHERE_MS = 5000;
let started = false;
let backfillDone = false;

async function fetchList(): Promise<void> {
  // `user_facing` makes the deacon drop its own sessions and never-used rows
  // BEFORE the limit, so the rail no longer pays for them. Measured 2026-07-30:
  // 833 of the 1,000 newest rows on this store were internal, i.e. 315 KB over
  // the wire to render 167 entries. The client-side filters below stay as a
  // fallback for an older deacon that ignores the flag.
  const result = await deaconRequest('session.list', { limit: 1000, user_facing: true });
  if (!result.ok) {
    store.setState({ error: result.error.message, loading: false });
    return;
  }
  const list = Array.isArray(result.value) ? result.value : [];
  store.setState({
    sessions: list
      .map(toRow)
      .filter((r): r is SessionRow => r !== undefined && !INTERNAL_SOURCES.has(r.source ?? ''))
      // Empty sessions are noise: a session row is created the moment one is
      // built, and plenty never get a turn — a health probe, an abandoned
      // "New session", a folder picked then cancelled. There is nothing to
      // resume in a conversation with no messages, and they crowd out real
      // ones. `undefined` is NOT filtered: that means the count is unknown
      // (an older deacon), not known-to-be-zero.
      .filter((r) => r.messageCount !== 0),
    error: undefined,
    loading: false,
  });
}

/** Refetch the shared list — for surfaces whose sessions are created outside
 * the desktop's deacon events (Butler's voice calls land in the same store on
 * disk but stream no notification here). No-op outside Tauri. */
export function refreshSessions(): void {
  if (isTauri()) void fetchList();
}

/** One-shot per app run: name pre-titling sessions so the rail stops showing
 * "deacon · 3f9c2a". The deacon replies `{started}` immediately and sweeps
 * DETACHED (its dispatcher is serial — an awaited sweep once froze every
 * other request behind ~30 model calls); each landed title streams in as a
 * `session.titled` event the subscription below already patches in. */
async function backfillTitlesOnce(): Promise<void> {
  if (backfillDone) return;
  backfillDone = true;
  const r = await deaconRequest('session.backfill_titles', { limit: 30 });
  if (!r.ok) return;
  // Back-compat: a pre-detach deacon replies with the finished counts instead.
  const v = r.value as { titled?: number };
  if (typeof v.titled === 'number' && v.titled > 0) void fetchList();
}

function ensureStarted(): void {
  if (started) return;
  started = true;
  if (!isTauri()) {
    store.setState({ loading: false });
    return;
  }
  void fetchList().then(backfillTitlesOnce);
  // A call and the terminal have engines of their own, whose events never come
  // here: when the newest chat is another or has more in it, the list is read again.
  let newest: string | undefined;
  setInterval(() => {
    if (document.hidden) return;
    void deaconRequest<unknown[]>('session.list', { limit: 1, user_facing: true }).then((r) => {
      if (!r.ok || !Array.isArray(r.value)) return;
      const now = JSON.stringify(r.value[0]);
      if (newest !== undefined && now !== newest) void fetchList();
      newest = now;
    });
  }, ELSEWHERE_MS);

  // Any session the list doesn't know yet → refetch so it appears live.
  // `session.created` fires at the deacon's single birth point (covers code
  // plans/runs, background tasks, http); `turn.started` kept for older
  // binaries that only announce the prompt.submit path.
  // `session.created` now carries the birth `source`. An agent-internal child
  // (a background_task job, a code_task run) is filtered out of the rail
  // anyway, so refetching 1000 rows to re-drop it is pure waste — and without
  // this the id stays permanently "unknown", so EVERY such birth refetched.
  const refetchIfUnknown = (event: { params: { session_id?: string; source?: string } }) => {
    const id = event.params.session_id;
    if (typeof event.params.source === 'string' && INTERNAL_SOURCES.has(event.params.source)) {
      return;
    }
    if (typeof id === 'string' && !store.getState().sessions.some((s) => s.id === id)) {
      void fetchList();
    }
  };
  subscribe({ method: 'session.created' }, refetchIfUnknown);
  subscribe({ method: 'turn.started' }, refetchIfUnknown);

  // A finished turn moves that session to the top of the rail (it sorts by
  // last-activity) and changes its message count. Neither is covered by
  // `refetchIfUnknown` above — it deliberately skips ids the list ALREADY
  // knows, which is exactly the resume-an-old-session case, so a resumed chat
  // kept both its stale position and its stale count. Refetch instead of
  // patching a local timestamp: the stamps come from the deacon and are only
  // ever string-compared, so inventing one here risks a format mismatch that
  // would sort wrongly.
  // `turn.interrupted` counts too: a stopped turn still persisted the user's
  // message and whatever streamed before the stop.
  const refetchAfterTurn = (event: { params: { session_id?: string } }) => {
    if (typeof event.params.session_id === 'string') void fetchList();
  };
  subscribe({ method: 'turn.complete' }, refetchAfterTurn);
  subscribe({ method: 'turn.interrupted' }, refetchAfterTurn);

  // First-turn titling announces `session.titled` — patch the matching row's
  // title in place rather than refetching. Older binaries never send it.
  subscribe({ method: 'session.titled' }, (event) => {
    const id = event.params.session_id;
    const title = event.params.title;
    if (typeof id !== 'string' || typeof title !== 'string') return;
    store.setState((prev) => ({ sessions: prev.sessions.map((s) => (s.id === id ? { ...s, title } : s)) }));
  });
}

function patch(id: string, change: Partial<SessionRow>): void {
  store.setState((prev) => ({ sessions: prev.sessions.map((s) => (s.id === id ? { ...s, ...change } : s)) }));
}

function requestThenSync(method: string, params: Record<string, unknown>): void {
  void deaconRequest(method, params).then((result) => {
    if (!result.ok) {
      store.setState({ error: result.error.message });
      void fetchList(); // roll the optimistic update back to disk truth
    }
  });
}

function rename(id: string, title: string): void {
  patch(id, { title });
  requestThenSync('session.rename', { session_id: id, title });
}

function togglePin(id: string): void {
  const next = !store.getState().sessions.find((s) => s.id === id)?.pinned;
  patch(id, { pinned: next });
  requestThenSync('session.pin', { session_id: id, pinned: next });
}

function toggleArchive(id: string): void {
  const next = !store.getState().sessions.find((s) => s.id === id)?.archived;
  patch(id, { archived: next });
  requestThenSync('session.archive', { session_id: id, archived: next });
}

function remove(id: string): void {
  store.setState((prev) => ({ sessions: prev.sessions.filter((s) => s.id !== id) }));
  requestThenSync('session.delete', { session_id: id });
}

export function useSessions(): SessionsState {
  useEffect(() => {
    ensureStarted();
  }, []);
  const sessions = useStore(store, (s) => s.sessions);
  const loading = useStore(store, (s) => s.loading);
  const error = useStore(store, (s) => s.error);
  return { sessions, loading, error, rename, togglePin, toggleArchive, remove };
}
