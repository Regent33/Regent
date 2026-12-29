'use client';
// What the Create page shows, from plain values: the start page (nothing open,
// nothing being made), or a project (open, opening, or being made). Pure
// layout, so the container wires the deacon in (CreateView) and the dev
// fixtures can render the same components with made-up data.
import { t } from '@/shared/i18n/t';
import type { LoadProblem } from '@/features/regent-create/domain/engine';
import { type FrameSource, posterUrl } from '@/features/regent-create/domain/preview';
import type { ProjectDetail, ProjectSummary } from '@/features/regent-create/domain/project';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import type { ExportsApi } from '@/features/regent-create/viewmodels/useExports';
import type { RecentState } from '@/features/regent-create/viewmodels/useProject';
import type { MenuId } from './ProjectHeader';
import { ProjectPage } from './ProjectPage';
import { StartPage } from './StartPage';

export interface CreatePageProps {
  /** The route's project name, if it has one. */
  readonly slug: string | undefined;
  readonly detail: ProjectDetail | undefined;
  /** Why the open project could not be read, if it could not. */
  readonly problem: LoadProblem | undefined;
  readonly recent: RecentState;
  readonly chat: CreateChat;
  readonly exports: ExportsApi;
  readonly now: number;
  readonly windows: boolean;
  /** Dev fixtures only: an inline page for the frame, and pictures for the cards. */
  readonly frame?: FrameSource;
  readonly poster?: (project: ProjectSummary) => string | undefined;
  readonly openMenu?: MenuId;
  readonly onBack: () => void;
  readonly onOpen: (slug: string) => void;
  readonly onRestore: (version: number) => void;
  readonly onSize: (width: number, height: number) => void;
  readonly onReveal: (name: string) => void;
}

export function CreatePage(p: CreatePageProps) {
  const s = t().create;
  // A project from the page before this one is not this one's.
  const detail = p.detail?.slug === p.slug ? p.detail : undefined;
  const making = p.slug === undefined && p.chat.state.items.length > 0;
  const opening = p.slug !== undefined && detail === undefined && p.problem === undefined;
  if (detail !== undefined || making || opening) {
    // Opened from the recent list: its size is known, so the skeleton has it.
    const expected = p.recent.rows.find((row) => row.slug === p.slug);
    return <ProjectPage {...p} detail={detail} making={making} expected={expected} />;
  }
  const problems = [p.problem, p.recent.problem];
  return (
    <StartPage
      chat={p.chat}
      engineOld={problems.some((x) => x?.kind === 'outdated')}
      notice={p.problem?.kind === 'failed' ? `${s.notFound} ${p.problem.message}` : undefined}
      recent={p.recent.rows}
      manage={p.recent.manage}
      posterOf={p.poster ?? ((x) => posterUrl(x.slug, x.version, p.windows))}
      now={p.now}
      onOpen={p.onOpen}
    />
  );
}
