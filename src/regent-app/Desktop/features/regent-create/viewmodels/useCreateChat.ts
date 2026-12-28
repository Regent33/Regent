'use client';
// A creation's conversation. It is an ordinary session, not a keyed one: a
// keyed session is chat-platform ingress and would run the owner's own turns
// jailed and untrusted. The slug does not exist until `create_project` first
// returns, so the page remembers which session made which project
// (data/sessionBinding.ts) and puts the project's name into every re-prompt,
// which keeps an edit right even when no conversation can be brought back.
import { useCallback, useEffect, useReducer, useRef } from 'react';
import { referencePrompt } from '../domain/references';
import { stageAttachments } from '@/features/chat/data/eventDetails';
import { t } from '@/shared/i18n/t';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { type DeaconEvent, subscribe } from '@/shared/state/deaconBus';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import { type TranscriptState, emptyTranscript, reduceTranscript } from '@/shared/kernel/transcript';
import { toChatEvents } from '@/features/regent-create/domain/chatEvents';
import { type Kind, slugFromResult } from '@/features/regent-create/domain/project';
import { createPrompt, editPrompt, historyItems } from '@/features/regent-create/domain/prompt';
import { UNFINISHED } from '@/features/regent-create/data/sessionBinding';
import type { CreateDeps } from '@/features/regent-create/di/createDeps';

const RPC_TURN_ERROR = -32000;
const CAPABILITIES = { capabilities: ['questions'] };

export interface CreateChat {
  readonly state: TranscriptState;
  /** What the person typed, and the kind they picked for a new brief (none
   * for Auto). The page decides what to say to the model. */
  readonly submit: (text: string, kind?: Kind, files?: readonly File[]) => void;
  /** Leaves this conversation for a blank start (a turn that made nothing). */
  readonly reset: () => void;
  /** The words of the last idea that made nothing yet. */
  readonly unfinished?: string;
  readonly takeUp: () => void;
  readonly dismiss: () => void;
  /** A re-prompt the person did not type (a kind or size change): shown as `shown`. */
  readonly send: (shown: string, prompt: string) => void;
  readonly stop: () => void;
  readonly respondApproval: (approved: boolean, feedback?: string, card?: string) => void;
  readonly respondQuestion: (answer: QuestionnaireAnswer) => void;
}

/** `onProject` is called with a slug each time `create_project` succeeds. */
export function useCreateChat(deps: CreateDeps, slug: string | undefined, onProject: (slug: string) => void): CreateChat {
  const [state, dispatch] = useReducer(reduceTranscript, emptyTranscript);
  const session = useRef<string | undefined>(undefined);
  const request = useRef(0);
  const bound = useRef<string | undefined>(slug);
  const creating = useRef<Promise<string | undefined> | undefined>(undefined);
  const unlisten = useRef<(() => void) | undefined>(undefined);
  const alive = useRef(true);
  const latest = useRef({ slug, onProject });
  latest.current = { slug, onProject };

  const onEvent = useCallback(
    (event: DeaconEvent) => {
      if (!alive.current) return;
      toChatEvents(event).forEach(dispatch);
      if (event.method !== 'tool.complete' || event.params.tool !== 'create_project' || event.params.is_error === true) return;
      const made = slugFromResult(event.params.result_summary);
      if (made === undefined || session.current === undefined) return;
      deps.bindings.set(made, session.current);
      if (deps.bindings.get(UNFINISHED)?.startsWith(session.current)) deps.bindings.forget?.(UNFINISHED);
      bound.current = made;
      latest.current.onProject(made);
    },
    [deps],
  );

  const attach = useCallback(
    (id: string) => {
      session.current = id;
      unlisten.current?.();
      unlisten.current = subscribe({ sessionId: id }, onEvent);
    },
    [onEvent],
  );

  const detach = useCallback(() => {
    request.current++;
    unlisten.current?.();
    unlisten.current = undefined;
    session.current = undefined;
    creating.current = undefined;
  }, []);

  /** Brings back the conversation that made `project` (undefined: the last one
   * that made nothing yet), if this browser knows it. */
  const resume = useCallback(
    async (project: string | undefined) => {
      const id = project === undefined ? deps.bindings.get(UNFINISHED)?.split(' ', 1)[0] : deps.bindings.get(project);
      const generation = request.current;
      if (id === undefined || !isTauri()) return;
      const [resumed, history] = await Promise.all([
        deaconRequest('session.resume', { session_id: id, ...CAPABILITIES }),
        deaconRequest<{ role?: string; text?: string }[]>('session.history', { session_id: id }),
      ]);
      if (!alive.current || request.current !== generation || bound.current !== project) return;
      if (!resumed.ok) {
        if (project !== undefined) return;
        deps.bindings.forget?.(UNFINISHED);
        return dispatch({ type: 'failed', message: resumed.error.message });
      }
      attach(id);
      if (history.ok && Array.isArray(history.value)) {
        const items = historyItems(history.value);
        if (items.length > 0) dispatch({ type: 'seeded', items });
      }
    },
    [deps, attach],
  );

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
      detach();
    };
  }, [detach]);

  // The page is on another project (or a new one): leave the old conversation.
  // A project that has just been made by THIS conversation is not another one.
  useEffect(() => {
    if (slug === bound.current && (slug === undefined || session.current !== undefined)) return;
    detach();
    dispatch({ type: 'reset' });
    bound.current = slug;
    if (slug !== undefined) void resume(slug);
  }, [slug, deps, detach, resume]);

  const ensure = useCallback(async (): Promise<string | undefined> => {
    if (session.current !== undefined) return session.current;
    if (creating.current) return creating.current;
    const pending = deaconRequest<{ session_id?: string }>('session.create', CAPABILITIES).then((made) => {
      if (creating.current !== pending) return undefined;
      if (!made.ok || typeof made.value?.session_id !== 'string') {
        dispatch({ type: 'failed', message: made.ok ? 'session.create returned no id' : made.error.message });
        return undefined;
      }
      attach(made.value.session_id);
      return made.value.session_id;
    }).finally(() => {
      if (creating.current === pending) creating.current = undefined;
    });
    creating.current = pending;
    return pending;
  }, [attach]);

  const send = useCallback(
    (shown: string, prompt: string, files: readonly File[] = []) => {
      const target = bound.current;
      const mine = ++request.current;
      const live = () => alive.current && bound.current === target && mine === request.current;
      dispatch({ type: 'submitted', text: shown });
      void (async () => {
        const id = await ensure();
        if (id === undefined || !live()) return;
        if (target === undefined && !deps.bindings.get(UNFINISHED)?.startsWith(id)) {
          deps.bindings.set(UNFINISHED, `${id} ${shown.replaceAll(/\s+/g, ' ').slice(0, 90)}`);
        }
        const staged = await stageAttachments(id, files, live);
        if (!live() || !staged) return;
        if ('error' in staged || staged.paths.length !== files.length) {
          dispatch({ type: 'failed', message: 'error' in staged ? staged.error : t().create.references.notReady });
          return;
        }
        const result = await deaconRequest('prompt.submit', {
          session_id: id, text: referencePrompt(prompt, files),
          ...(files.length ? { attachments: staged.paths } : {}),
        });
        if (!live() || result.ok) return;
        const code = (result.error.cause as { code?: number } | undefined)?.code;
        // A turn that fails arrives as turn.complete {error}; the rest never will.
        if (result.error.kind !== 'rpc' || code !== RPC_TURN_ERROR) {
          dispatch({ type: 'failed', message: result.error.message });
        }
      })().catch((cause) => {
        if (live()) dispatch({ type: 'failed', message: String(cause) });
      });
    },
    [ensure, deps],
  );

  const submit = useCallback(
    (text: string, kind?: Kind, files?: readonly File[]) => {
      const current = latest.current.slug;
      send(text, current === undefined ? createPrompt(text, kind) : editPrompt(current, text), files);
    },
    [send],
  );

  const reset = useCallback(() => {
    detach();
    dispatch({ type: 'reset' });
  }, [detach]);

  const stop = useCallback(() => {
    request.current++;
    dispatch({ type: 'ended' });
    if (session.current !== undefined) void deaconRequest('turn.interrupt', { session_id: session.current });
  }, []);

  const respondApproval = useCallback((approved: boolean, feedback?: string, card?: string) => {
    if (session.current === undefined) return;
    dispatch({ type: 'approval-resolved', approved });
    void deaconRequest('approval.respond', {
      session_id: session.current,
      approved,
      ...(feedback === undefined || feedback === '' ? {} : { feedback }),
      ...(card === undefined ? {} : { card }),
    });
  }, []);

  const respondQuestion = useCallback((answer: QuestionnaireAnswer) => {
    if (session.current === undefined) return;
    dispatch({ type: 'question-resolved', answer });
    void deaconRequest('question.respond', { session_id: session.current, answer });
  }, []);

  const kept = deps.bindings.get(UNFINISHED);
  const unfinished = kept?.slice(kept.indexOf(' ') + 1);
  const takeUp = useCallback(() => void resume(undefined), [resume]);
  const dismiss = useCallback(() => deps.bindings.forget?.(UNFINISHED), [deps]);

  return { state, unfinished, takeUp, dismiss, submit, reset, send, stop, respondApproval, respondQuestion };
}
