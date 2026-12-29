'use client';
// `/dev/create`: the real Create page components on made-up data, for
// screenshots without the desktop shell's engine. Dev builds only (the route
// is wired behind import.meta.env.DEV in app/main.tsx). Query:
//   ?state=start|old|making|motion|mockup|loading
//   ?theme=light|dark   ?open=export|history|size   ?still (no transitions)
//   ?pick=<button text> (press it, e.g. Custom)   ?focus=<aria-label> (keyboard-focus it)
//   ?src=<url> (the frame loads this page instead: one served with the clock,
//   to drive the transport headlessly)   ?warned (the latest write had timeline warnings)
import { useEffect } from 'react';
import { emptyTranscript, type TranscriptItem } from '@/shared/kernel/transcript';
import { setMode } from '@/shared/state/theme';
import type { ExportJob } from '@/features/regent-create/domain/exports';
import type { ProjectDetail, ProjectSummary } from '@/features/regent-create/domain/project';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import type { ExportsApi } from '@/features/regent-create/viewmodels/useExports';
import type { RecentState } from '@/features/regent-create/viewmodels/useProject';
import { CreatePage } from '../CreatePage';
import type { MenuId } from '../ProjectHeader';
import { FRAMES, JOBS, MOCKUP, MOCKUP_CHAT, MOTION, MOTION_CHAT, NOW, RECENT, posterOf } from './fixtures';

const noop = () => {};

const chatOf = (items: readonly TranscriptItem[], busy = false): CreateChat => ({
  state: { ...emptyTranscript, items: [...items], busy },
  submit: noop,
  reset: noop, takeUp: noop, dismiss: noop,
  send: noop,
  stop: noop,
  respondApproval: noop,
  respondQuestion: noop,
});

const exportsOf = (jobs: readonly ExportJob[]): ExportsApi => ({
  jobs,
  start: noop,
  busy: (f) => jobs.some((j) => j.format === f && j.state === 'working'),
  startError: undefined,
});

interface Scene {
  readonly slug?: string;
  readonly detail?: ProjectDetail;
  readonly recent: RecentState;
  readonly chat: CreateChat;
  readonly jobs?: readonly ExportJob[];
  readonly frame?: string;
}

const listed = (rows: readonly ProjectSummary[]): RecentState => ({ rows, problem: undefined });

const SCENES: Record<string, Scene> = {
  start: { recent: listed(RECENT), chat: chatOf([]) },
  old: { recent: { rows: [], problem: { kind: 'outdated' } }, chat: chatOf([]) },
  making: { recent: listed([]), chat: chatOf([{ kind: 'user', text: 'A 6 second title card for a cooking show.' }], true) },
  motion: { slug: MOTION.slug, detail: MOTION, recent: listed([]), chat: chatOf(MOTION_CHAT), jobs: JOBS, frame: FRAMES.motion },
  mockup: { slug: MOCKUP.slug, detail: MOCKUP, recent: listed([]), chat: chatOf(MOCKUP_CHAT), frame: FRAMES.mockup },
  loading: { slug: 'launch-sting', recent: listed([]), chat: chatOf([]) },
};

export function CreateFixture() {
  const q = new URLSearchParams(window.location.search);
  const scene = SCENES[q.get('state') ?? 'start'] ?? SCENES.start;
  const theme = q.get('theme');
  const open = q.get('open');
  const [pick, focus, src] = [q.get('pick'), q.get('focus'), q.get('src')];
  useEffect(() => {
    if (theme === 'light' || theme === 'dark') setMode(theme);
  }, [theme]);
  useEffect(() => {
    // After the page has settled: press a button by its text, or focus one as the keyboard would.
    const id = setTimeout(() => {
      if (pick !== null) [...document.querySelectorAll('button')].find((b) => b.textContent?.trim() === pick)?.click();
      if (focus !== null) {
        document.querySelector<HTMLElement>(`[aria-label="${CSS.escape(focus)}"]`)?.focus({ focusVisible: true } as FocusOptions);
      }
    }, 300);
    return () => clearTimeout(id);
  }, [pick, focus]);
  if (scene === undefined) return null;
  return (
    <>
      {/* For screenshots: headless capture does not run transitions to their end
          (the shell's boot fade was caught half way), so a still page has none. */}
      {q.has('still') && <style>{'*,*::before,*::after{transition:none!important;animation:none!important}'}</style>}
      <CreatePage
        slug={scene.slug}
        detail={scene.detail !== undefined && q.has('warned') ? { ...scene.detail, offTimeline: true } : scene.detail}
        problem={undefined}
        recent={scene.recent}
        chat={scene.chat}
        exports={exportsOf(scene.jobs ?? [])}
        now={NOW}
        windows={false}
        frame={src !== null ? { src } : scene.frame === undefined ? undefined : { srcDoc: scene.frame }}
        poster={posterOf}
        openMenu={open === 'export' || open === 'history' || open === 'size' ? (open as MenuId) : undefined}
        onBack={noop}
        onOpen={noop}
        onRestore={noop}
        onSize={noop}
        onReveal={noop}
      />
    </>
  );
}
