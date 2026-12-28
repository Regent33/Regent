'use client';
// The exports started from the page and how they are going. The deacon tags
// every progress and done event with its project and job; the reducer keeps
// them apart (domain/exports.ts).
import { useCallback, useEffect, useReducer, useRef, useState } from 'react';
import type { CreateClient } from '@/features/regent-create/data/createClient';
import {
  type ExportEvent,
  type ExportJob,
  type ExportsState,
  type FormatDef,
  type FormatId,
  isRunning,
  jobsFor,
  noExports,
  reduceExports,
} from '@/features/regent-create/domain/exports';
import type { CreateDeps } from '@/features/regent-create/di/createDeps';

export interface ExportsApi {
  /** This project's jobs, newest first. */
  readonly jobs: readonly ExportJob[];
  readonly start: (format: FormatDef) => void;
  /** True from the click until the job ends: the format's row waits. The
   * job only exists once the deacon has answered, so a quick second click
   * has to be stopped here, before it. */
  readonly busy: (format: FormatId) => boolean;
  /** Why the last start failed (before any job existed), if it did. */
  readonly startError: string | undefined;
}

/** Every export line goes to the reducer, a job the page has not met yet too:
 * its reply and its lines travel apart, so a fast job's end can come first and
 * must still end it (M6). `onDone` runs when one of the open project's ends. */
export const forwardExports = (
  client: Pick<CreateClient, 'onExport'>,
  dispatch: (event: ExportEvent) => void,
  openSlug: () => string | undefined,
  onDone: () => void,
) =>
  client.onExport((event) => {
    dispatch(event);
    if (event.type === 'done' && event.slug === openSlug()) onDone();
  });

/** `onDone` runs when one of this project's exports ends, to refresh its list. */
export function useExports(deps: CreateDeps, slug: string | undefined, onDone: () => void): ExportsApi {
  const [state, dispatch] = useReducer(reduceExports, noExports as ExportsState);
  const [startError, setStartError] = useState<string>();
  const [pending, setPending] = useState<readonly FormatId[]>([]);
  const pendingRef = useRef<readonly FormatId[]>([]);
  const done = useRef(onDone);
  done.current = onDone;
  const slugRef = useRef(slug);
  slugRef.current = slug;
  const jobs = slug === undefined ? [] : jobsFor(state, slug);
  const jobsRef = useRef(jobs);
  jobsRef.current = jobs;

  const mark = (next: readonly FormatId[]) => {
    pendingRef.current = next;
    setPending(next);
  };
  const busy = (format: FormatId) => pending.includes(format) || isRunning(jobs, format);

  useEffect(() => forwardExports(deps.client, dispatch, () => slugRef.current, () => done.current()), [deps]);

  const start = useCallback(
    (format: FormatDef) => {
      const wanted = slugRef.current;
      if (wanted === undefined) return;
      if (pendingRef.current.includes(format.id) || isRunning(jobsRef.current, format.id)) return;
      setStartError(undefined);
      mark([...pendingRef.current, format.id]);
      void deps.client.startExport(wanted, format).then((reply) => {
        if (reply.ok) dispatch({ type: 'started', job: reply.value, slug: wanted, format: format.id });
        else setStartError(reply.error.message);
        mark(pendingRef.current.filter((id) => id !== format.id));
      });
    },
    [deps],
  );

  return { jobs, start, busy, startError };
}
