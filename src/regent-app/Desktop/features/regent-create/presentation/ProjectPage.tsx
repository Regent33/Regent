'use client';
// A project: the header over two panes, the conversation (360px, 320px under
// a 1280px window) beside the stage, which takes the rest. The same layout
// holds while a project opens or is being made, with the stage drawn as a
// skeleton, so nothing moves when it arrives.
import { t } from '@/shared/i18n/t';
import { usePaper } from '@/shared/ui/dots/paper';
import { type FrameSource, previewUrl } from '@/features/regent-create/domain/preview';
import type { ProjectDetail } from '@/features/regent-create/domain/project';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import type { ExportsApi } from '@/features/regent-create/viewmodels/useExports';
import { ChatPane } from './ChatPane';
import { type MenuId, ProjectHeader } from './ProjectHeader';
import { Stage } from './Stage';
import { type FrameSize, StageSkeleton } from './StageSkeleton';

export interface ProjectPageProps {
  readonly detail: ProjectDetail | undefined;
  readonly making: boolean;
  /** The size the project will have, when the list already said it. */
  readonly expected?: FrameSize;
  readonly chat: CreateChat;
  readonly exports: ExportsApi;
  readonly windows: boolean;
  /** An inline page for the frame instead of the project's own address (dev fixtures). */
  readonly frame?: FrameSource;
  readonly openMenu?: MenuId;
  readonly onBack: () => void;
  readonly onRestore: (version: number) => void;
  readonly onSize: (width: number, height: number) => void;
  readonly onReveal: (name: string) => void;
}

export function ProjectPage(p: ProjectPageProps) {
  const s = t().create;
  usePaper('paper');
  return (
    <div className="flex h-full min-h-0 flex-col">
      <ProjectHeader
        detail={p.detail}
        making={p.making}
        busy={p.chat.state.busy}
        exports={p.exports}
        openMenu={p.openMenu}
        onBack={p.onBack}
        onRestore={p.onRestore}
        onReveal={p.onReveal}
      />
      <div className="flex min-h-0 flex-1">
        <section
          aria-label={s.conversation}
          data-words
          className="flex w-80 shrink-0 flex-col xl:w-90"
        >
          <ChatPane chat={p.chat} opening={p.detail === undefined && !p.making} />
        </section>
        {p.detail !== undefined ? (
          <Stage
            detail={p.detail}
            source={p.frame ?? { src: previewUrl(p.detail.slug, p.windows) }}
            openMenu={p.openMenu}
            onSize={p.onSize}
          />
        ) : (
          <StageSkeleton
            state={!p.making ? 'opening' : p.chat.state.busy ? 'making' : 'nothing'}
            size={p.expected}
          />
        )}
      </div>
    </div>
  );
}
