'use client';
// One project's details, read from the deacon, and the lists around it. A
// failed read says why (domain/engine.ts): an engine from before Create is its
// own problem, not "this creation could not be opened".
import { useCallback, useEffect, useRef, useState } from 'react';
import { manageProject } from '../data/createClient';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import { subscribe } from '@/shared/state/deaconBus';
import { type LoadProblem, classifyFailure } from '@/features/regent-create/domain/engine';
import { type ProjectDetail, type ProjectSummary, byRecent, isEditOf } from '@/features/regent-create/domain/project';
import type { CreateDeps } from '@/features/regent-create/di/createDeps';

export interface ProjectState {
  readonly detail: ProjectDetail | undefined;
  readonly problem: LoadProblem | undefined;
  readonly refresh: () => Promise<void>;
  readonly restore: (version: number) => Promise<void>;
}

/** Refreshes the open project on an edit of it from anywhere: this page's
 * chat, the main chat, a second window. So the filter names no session (M7). */
export const watchEdits = (listen: typeof subscribe, openSlug: () => string | undefined, refresh: () => void) =>
  listen({ method: 'tool.complete' }, (event) => {
    if (isEditOf(event, openSlug())) refresh();
  });

export function useProject(deps: CreateDeps, slug: string | undefined): ProjectState {
  const [detail, setDetail] = useState<ProjectDetail>();
  const [problem, setProblem] = useState<LoadProblem>();
  const current = useRef(slug);
  current.current = slug;

  const refresh = useCallback(async () => {
    const wanted = current.current;
    if (wanted === undefined || !isTauri()) return;
    const reply = await deps.client.get(wanted);
    if (current.current !== wanted) return; // the page moved on while this was in flight
    if (reply.ok) {
      setDetail(reply.value);
      setProblem(undefined);
    } else setProblem(classifyFailure(reply.error));
  }, [deps]);

  useEffect(() => {
    setDetail(undefined);
    setProblem(undefined);
    if (slug !== undefined) void refresh();
  }, [slug, refresh]);

  useEffect(() => watchEdits(subscribe, () => current.current, () => void refresh()), [refresh]);

  const restore = useCallback(
    async (version: number) => {
      const wanted = current.current;
      if (wanted === undefined) return;
      const reply = await deps.client.restore(wanted, version);
      if (current.current !== wanted) return;
      if (reply.ok) setDetail(reply.value);
      else setProblem(classifyFailure(reply.error));
    },
    [deps],
  );

  return { detail, problem, refresh, restore };
}

export interface RecentState {
  readonly manage?: import('../domain/project').ManageProject;
  readonly rows: readonly ProjectSummary[];
  readonly problem: LoadProblem | undefined;
}

/** The recent creations shown when none is open, newest first. */
export function useRecent(deps: CreateDeps, enabled: boolean): RecentState {
  const [state, setState] = useState<RecentState>({ rows: [], problem: undefined });
  useEffect(() => {
    if (!enabled || !isTauri()) return;
    let alive = true;
    void deps.client.list().then((reply) => {
      if (!alive) return;
      setState(reply.ok ? { rows: byRecent(reply.value), problem: undefined } : { rows: [], problem: classifyFailure(reply.error) });
    });
    return () => {
      alive = false;
    };
  }, [deps, enabled]);
  return {
    ...state,
    async manage(slug, action) {
      const problem = await manageProject(slug, action);
      if (problem) return problem;
      if (action === 'delete') deps.bindings.forget?.(slug);
      setState((old) => ({
        ...old,
        rows: action === 'delete'
          ? old.rows.filter((row) => row.slug !== slug)
          : old.rows.map((row) => row.slug === slug ? { ...row, archived: action === 'archive' } : row),
      }));
      return undefined;
    },
  };
}
