'use client';
// The live background jobs, shared by the job card, the sidebar spinner and
// the header chip (workers T3). One store, started on first use: `job.list`
// for what is already running, then `job.started` / `job.progress` /
// `job.paused` / `job.resumed` / `job.finished` from the deacon bus. The ledger is the source of truth; this
// only mirrors it.
import { useEffect, useMemo } from 'react';
import { notifyIfAway } from '@/shared/infrastructure/notify';
import { deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { createStore, useStore } from '@/shared/state/store';
import { t } from '@/shared/i18n/t';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';
import {
  type JobAsk,
  type JobEvent,
  type JobView,
  jobNotification,
  jobsFor,
  reduceJobs,
  runningParents,
} from '@/features/jobs/domain/jobs';

const store = createStore<{ jobs: readonly JobView[] }>({ jobs: [] });
let started = false;

function apply(event: JobEvent): void {
  store.setState((s) => ({ jobs: reduceJobs(s.jobs, event) }));
}

async function refresh(): Promise<void> {
  const listed = await deaconRequest<unknown[]>('job.list', {});
  if (!listed.ok || !Array.isArray(listed.value)) return;
  const { jobs } = store.getState();
  const now = reduceJobs(jobs, { type: 'listed', rows: listed.value });
  if (JSON.stringify(now) !== JSON.stringify(jobs)) store.setState({ jobs: now });
}

/** A call's jobs run in an engine of its own, whose events never come here: their
 * steps stood still until a restart (owner, 2026-12-31). The ledger has them all. */
const REFRESH_MS = 2000;

const toldOf = new Set<string>();
/** On the desktop too, when the window is in the background. */
function tellIfAsked(): void {
  for (const { asks, label } of store.getState().jobs) {
    const id = asks?.card ?? asks?.questionnaire?.id;
    if (id === undefined || toldOf.has(id)) continue;
    toldOf.add(id);
    notifyIfAway(t().jobs.needsYou, `${label}: ${(asks?.questionnaire?.questions[0]?.prompt ?? asks?.action ?? '').slice(0, 160)}`);
  }
}

/** Answers what a job waits on; the list then says whether it still does. */
export async function answerJob(asks: JobAsk, answer: QuestionnaireAnswer | boolean): Promise<void> {
  await (typeof answer === 'boolean'
    ? deaconRequest('approval.respond', { session_id: asks.sessionId, approved: answer, card: asks.card })
    : deaconRequest('question.respond', { session_id: asks.sessionId, answer }));
  await refresh();
}

function ensureStarted(): void {
  if (started || !isTauri()) return;
  started = true;
  subscribe({ method: 'job.started' }, (e) => {
    apply({ type: 'started', params: e.params, now: Date.now() / 1000 });
  });
  subscribe({ method: 'job.progress' }, (e) => apply({ type: 'progress', params: e.params }));
  // A question of a job belongs to no open chat: the list knows whose it is.
  for (const method of ['approval.request', 'question.request']) {
    subscribe({ method }, () => { if (store.getState().jobs.length > 0) void refresh().then(tellIfAsked); });
  }
  subscribe({ method: 'job.paused' }, (e) => apply({ type: 'held', params: e.params, held: true }));
  subscribe({ method: 'job.resumed' }, (e) => apply({ type: 'held', params: e.params, held: false }));
  subscribe({ method: 'job.finished' }, (e) => {
    apply({ type: 'finished', params: e.params });
    // T7: the OS hears about it too when the window is in the background.
    const { label, state } = e.params;
    if (typeof label === 'string' && label !== '') {
      const note = jobNotification(label, typeof state === 'string' ? state : 'finished');
      notifyIfAway(note.title, note.body);
    }
  });
  void refresh();
  setInterval(() => { if (!document.hidden) void refresh(); }, REFRESH_MS);
}

/** Every live job, in start order. */
export function useJobs(): readonly JobView[] {
  useEffect(ensureStarted, []);
  return useStore(store, (s) => s.jobs);
}

/** The live jobs a chat started: its cards. */
export function useSessionJobs(sessionId: string | undefined): readonly JobView[] {
  const jobs = useJobs();
  return useMemo(() => jobsFor(jobs, sessionId), [jobs, sessionId]);
}

/** Chats with work running for them: the sidebar's spinner set. */
export function useRunningParents(): ReadonlySet<string> {
  const jobs = useJobs();
  return useMemo(() => runningParents(jobs), [jobs]);
}

/** Asks the deacon to stop a job. Cooperative: the job stops at its next check
 * (within 15 s) and then reports itself cancelled through `job.finished`. */
export function cancelJob(id: string): void {
  apply({ type: 'cancelling', id });
  void deaconRequest('job.cancel', { id });
}

type Asked = { readonly requested?: boolean };

/** Asks a job to hold still after the step it is on, or to go on. When the
 * deacon says no (the job just ended), the ledger says what is true. */
export async function pauseJob(id: string, pause: boolean): Promise<void> {
  apply({ type: 'pausing', id, pause });
  const asked = await deaconRequest<Asked>(pause ? 'job.pause' : 'job.resume', { id });
  if (!asked.ok || asked.value?.requested !== true) void refresh();
}

/** Tells a running job something; it reads it before its next step. False
 * when it could not be told. */
export async function tellJob(id: string, text: string): Promise<boolean> {
  const asked = await deaconRequest<Asked>('job.steer', { id, text });
  return asked.ok && asked.value?.requested === true;
}

/** The worker's transcript id, for the read-only view (`job.get`). */
export async function jobSessionId(id: string): Promise<string | undefined> {
  const got = await deaconRequest<{ session_id?: string | null }>('job.get', { id });
  return got.ok && typeof got.value?.session_id === 'string' ? got.value.session_id : undefined;
}
