'use client';
// One chat session: lazy `session.create` on first submit (or `session.resume`
// + `session.history` seeding for an existing id — fired in parallel, with a
// `resuming` flag so the UI shows progress), wire events mapped into the pure
// transcript reducer. Events are the source of truth for turn state — the
// `prompt.submit` response only resolves when the whole turn ends, and its
// -32000 failures duplicate the `turn.complete {error}` notification, so
// those are ignored here. Mutating tool actions arrive as `approval.request`
// and MUST be answered (`approval.respond`) or the deacon denies at 120s.
// Event/history mapping helpers live in data/eventDetails.ts; the code_task
// follow-along lives in data/codeFlow.ts.
import { type Dispatch, startTransition, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { goOnAs } from '@/shared/state/tabs';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { type ChatEvent, type TranscriptState, emptyTranscript, reduceTranscript } from '@/shared/kernel/transcript';
import {
  type HistoryRow,
  rowToItems,
} from '@/features/chat/data/eventDetails';
import { chatEvents } from '@/features/chat/data/chatEvents';
import { backToChat, leaveChat } from '@/features/chat/data/leftChats';
import { type CodeFlow, followCode } from '@/features/chat/data/codeFlow';
import { useJobNotices } from '@/features/chat/viewmodels/useJobNotices';

import { useChatSubmit } from './useChatSubmit';
import { useFollow } from './useFollow';
import { useGoesOn } from './useGoesOn';

export interface ChatSession {
  readonly state: TranscriptState;
  readonly resuming: boolean;
  /** The live session id once created/resumed (undefined before the first
   * submit on a brand-new chat) — lets surfaces like the composer's activity
   * timer subscribe to this session's turn activity on the shared bus. */
  readonly sessionId: string | undefined;
  /** `onDisk`: files an earlier message already staged. */
  readonly submit: (text: string, attachments?: readonly File[], onDisk?: readonly string[]) => void;
  readonly dispatch: Dispatch<ChatEvent>;
  /** `barge` marks an interruption made to send something else — it ends the
   * turn with a quiet acknowledgement instead of the backend's failure line. */
  readonly stop: (barge?: boolean) => void;
  readonly respondApproval: (approved: boolean, feedback?: string, card?: string) => void;
  readonly respondQuestion: (answer: QuestionnaireAnswer) => void;
  /** Resolve (creating on first use) this chat's session. The coding panel
   * calls it with a folder when the user opens one before ever sending a
   * message; single-flighted with the composer's own create. */
  readonly ensureSession: (
    workspace?: string,
  ) => Promise<{ ok: true; id: string } | { ok: false; error: string }>;
}

export function useChatSession(initialSessionId?: string): ChatSession {
  // Kept in a ref too: leaving hands over the very last of it (leftChats).
  const [state, setState] = useState(emptyTranscript);
  const latest = useRef(state);
  const dispatch = useCallback((event: ChatEvent) => {
    latest.current = reduceTranscript(latest.current, event);
    setState(latest.current);
  }, []);
  // From the first frame: an old chat must never pass for a new one.
  const [resuming, setResuming] = useState(() => initialSessionId !== undefined && isTauri());
  const [sessionId, setSessionId] = useState<string | undefined>(undefined);
  const sessionRef = useRef<string | undefined>(undefined);
  const unlistenRef = useRef<(() => void) | undefined>(undefined);
  const aliveRef = useRef(true);
  // In-flight `session.create` — a rapid double-send (two submits racing
  // before the first create resolves) must share ONE request, not each fire
  // their own and leave a duplicate, mostly-empty session behind.
  const createPromiseRef = useRef<Promise<{ id: string } | { error: string }> | undefined>(undefined);

  // Set by `stop(true)` and consumed by the next turn.interrupted, so the
  // event can tell a barge-in from a plain Stop; the counter rotates the
  // acknowledgement wording across a conversation.
  const bargeRef = useRef(false);
  const bargeCountRef = useRef(0);

  // The coding session at work for this chat, if there is one.
  const codeRef = useRef<CodeFlow | undefined>(undefined);
  useFollow(resuming ? undefined : sessionId, state.busy, dispatch);
  // A background job that finishes while nobody is typing announces itself.
  useJobNotices(dispatch, aliveRef, state.items.length > 0);

  const onEvent = useMemo(
    () => chatEvents({
      dispatch, aliveRef, bargeRef, bargeCountRef,
      code: { begin: () => codeRef.current?.begin(), end: () => codeRef.current?.end() },
    }),
    [dispatch],
  );

  const attach = useCallback(
    (id: string) => {
      sessionRef.current = id;
      setSessionId(id);
      unlistenRef.current?.();
      unlistenRef.current = subscribe({ sessionId: id }, onEvent);
    },
    [onEvent],
  );

  useGoesOn(sessionId, state.busy, aliveRef, attach);

  // Resume an existing session on mount and seed its stored transcript; a new
  // session is created lazily on the first submit instead.
  useEffect(() => {
    aliveRef.current = true;
    const went = initialSessionId !== undefined && isTauri() ? backToChat(initialSessionId) : undefined;
    const code = followCode(dispatch, went?.work);
    codeRef.current = code;
    if (initialSessionId !== undefined && isTauri()) {
      if (went !== undefined) {
        dispatch({ type: 'back', state: went.state });
        attach(initialSessionId);
      }
      setResuming(went === undefined);
      void (async () => {
        // Independent calls — history is a pure read; run them concurrently.
        const [resumed, history] = await Promise.all([
          deaconRequest<{ session_id?: string }>('session.resume', { session_id: initialSessionId, capabilities: ['questions'] }),
          went === undefined ? deaconRequest<HistoryRow[]>('session.history', { session_id: initialSessionId }) : undefined,
        ]);
        if (!aliveRef.current) return;
        // One that was shortened goes on under its newest number.
        const now = (resumed.ok ? resumed.value?.session_id : undefined) ?? initialSessionId;
        if (now !== initialSessionId) goOnAs(initialSessionId, now);
        if (went !== undefined) return now === initialSessionId ? undefined : attach(now);
        if (!resumed.ok) {
          dispatch({ type: 'failed', message: resumed.error.message });
          setResuming(false);
          return;
        }
        attach(now);
        // A long chat is drawn in small steps: in one go the App stood still.
        startTransition(() => {
          if (history?.ok === true && Array.isArray(history.value)) {
            const items = history.value.flatMap(rowToItems);
            if (items.length > 0) dispatch({ type: 'seeded', items });
          }
          setResuming(false); // together with the messages, not before them
        });
      })();
    }
    return () => {
      aliveRef.current = false;
      unlistenRef.current?.();
      unlistenRef.current = undefined;
      const work = code.leave();
      if (sessionRef.current !== undefined) leaveChat(sessionRef.current, latest.current, work);
    };
  }, [initialSessionId, attach, dispatch]);

  /// Resolve this chat's session, creating it on first use. Single-flighted:
  /// a rapid double-send (or a folder opened while a submit is in flight) must
  /// share ONE `session.create`, not leave a duplicate empty session behind.
  /// `workspace` only applies to the call that actually performs the create —
  /// a session's root is fixed at birth.
  const ensureSession = useCallback(
    async (workspace?: string): Promise<{ ok: true; id: string } | { ok: false; error: string }> => {
      const existing = sessionRef.current;
      if (existing !== undefined) return { ok: true, id: existing };
      if (createPromiseRef.current === undefined) {
        createPromiseRef.current = (async (): Promise<{ id: string } | { error: string }> => {
          const created = await deaconRequest<{ session_id?: string }>('session.create', {
            // Without this the deacon deliberately flattens a structured
            // question to numbered text on `approval.request`, because an
            // older app would otherwise wait out the full 120s timeout with
            // nothing on screen.
            capabilities: ['questions'],
            ...(workspace === undefined ? {} : { workspace }),
          });
          if (!created.ok || typeof created.value?.session_id !== 'string') {
            return { error: created.ok ? 'session.create returned no id' : created.error.message };
          }
          attach(created.value.session_id);
          return { id: created.value.session_id };
        })().finally(() => {
          createPromiseRef.current = undefined;
        });
      }
      const result = await createPromiseRef.current;
      return 'error' in result ? { ok: false, error: result.error } : { ok: true, id: result.id };
    },
    [attach],
  );

  const submit = useChatSubmit(ensureSession, dispatch, aliveRef);

  const stop = useCallback((barge?: boolean) => {
    const sessionId = sessionRef.current;
    if (sessionId === undefined) return;
    bargeRef.current = barge === true;
    void deaconRequest('turn.interrupt', { session_id: sessionId });
  }, []);

  // `feedback` is the free-text answer to a plain `ask_user` question. The
  // deacon has always accepted it on `approval.respond`; this app never sent
  // it, so until now the only answer it could give was yes or no.
  const respondApproval = useCallback((approved: boolean, feedback?: string, card?: string) => {
    // A coding session that asks waits for the answer itself.
    const open = latest.current.items.findLast((i) => i.kind === 'approval' && i.resolved === undefined && (card === undefined || i.card === card));
    const asks = open?.kind === 'approval' ? open : undefined;
    const sessionId = asks?.session ?? sessionRef.current;
    if (sessionId === undefined) return;
    dispatch({ type: 'approval-resolved', approved });
    const its = card ?? asks?.card;
    void deaconRequest('approval.respond', {
      session_id: sessionId,
      approved,
      ...(feedback === undefined || feedback === '' ? {} : { feedback }),
      ...(its === undefined ? {} : { card: its }),
    });
  }, [dispatch]);

  const respondQuestion = useCallback((answer: QuestionnaireAnswer) => {
    const asks = latest.current.items.findLast((i) => i.kind === 'question' && i.questionnaire.id === answer.questionnaire_id);
    const sessionId = (asks?.kind === 'question' ? asks.session : undefined) ?? sessionRef.current;
    if (sessionId === undefined) return;
    // Stamp the transcript first: the card becomes its own summary immediately
    // rather than after a round trip, and a second click finds nothing to send.
    dispatch({ type: 'question-resolved', answer });
    void deaconRequest('question.respond', { session_id: sessionId, answer });
  }, [dispatch]);

  return {
    state,
    resuming,
    sessionId,
    dispatch,
    submit,
    stop,
    respondApproval,
    respondQuestion,
    ensureSession,
  };
}
