'use client';
// Where a creation starts: the prompt box, the kind to make under it (Auto by
// default), and what was made lately, as pictures. Nothing here is empty until
// it has something to show.
import { useId, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { DesktopIcon, MovieIcon, PointIcon, WandIcon } from '@/shared/ui/iconsPages';
import { PageFrame } from '@/shared/ui/PageFrame';
import { Segmented } from '@/shared/ui/Segmented';
import { KINDS, type Kind, type ProjectSummary } from '@/features/regent-create/domain/project';
import type { CreateChat } from '@/features/regent-create/viewmodels/useCreateChat';
import { Banner } from './Banner';
import { PromptBox } from './PromptBox';
import { RecentGrid } from './RecentGrid';

type Choice = 'auto' | Kind;
const SIGNS = { auto: WandIcon, motion: MovieIcon, mockup: DesktopIcon, prototype: PointIcon };

export interface StartPageProps {
  readonly chat: CreateChat;
  /** The engine cannot make projects: the box is off and a banner says why. */
  readonly engineOld: boolean;
  /** A creation that could not be opened, in words. */
  readonly notice?: string;
  readonly recent: readonly ProjectSummary[];
  readonly posterOf: (project: ProjectSummary) => string | undefined;
  readonly now: number;
  readonly manage?: import('../domain/project').ManageProject | undefined;
  readonly onOpen: (slug: string) => void;
}

export function StartPage(p: StartPageProps) {
  const s = t().create;
  const ids = useId();
  const [text, setText] = useState('');
  const [choice, setChoice] = useState<Choice>('auto');
  const [dismissed, setDismissed] = useState(false);
  const help = (c: Choice) => (c === 'auto' ? s.kindAutoHelp : s.kindHelp[c]);
  const helpId = (c: Choice) => `${ids}-${c}`;
  const bannerId = `${ids}-engine`;
  const send = (files: readonly File[]) => {
    const brief = text.trim();
    if (brief === '' || p.engineOld || p.chat.state.busy) return;
    setText('');
    p.chat.submit(brief, choice === 'auto' ? undefined : choice, files);
  };
  const choices: Choice[] = ['auto', ...KINDS];
  return (
    <PageFrame title={s.startTitle} about={s.startHint}>
      {p.engineOld && <Banner id={bannerId} className="mb-3">{s.engineOld}</Banner>}
      {p.notice !== undefined && <Banner className="mb-3">{p.notice}</Banner>}
      <PromptBox
        variant="hero"
        value={text}
        onChange={setText}
        onSubmit={send}
        placeholder={s.promptNew}
        locked={p.engineOld ? s.promptLocked : undefined}
        describedBy={p.engineOld ? bannerId : undefined}
        autoFocus
      />
      {/* Off with the prompt box when the engine is too old: nothing to choose for. */}
      <fieldset disabled={p.engineOld} className="on-paper mt-3 w-max max-w-full">
        <Segmented
          label={s.kindLabel}
          look="chips"
          value={choice}
          onChange={setChoice}
          options={choices.map((c) => {
            const Sign = SIGNS[c];
            return {
              id: c,
              label: c === 'auto' ? s.kindAuto : s.kinds[c],
              icon: <Sign className="size-4" />,
              title: help(c),
              describedBy: helpId(c),
            };
          })}
        />
      </fieldset>
      {choices.map((c) => (
        <span key={c} id={helpId(c)} className="sr-only">
          {help(c)}
        </span>
      ))}
      {!p.engineOld && (
        <p className="on-paper mt-1.5 w-max max-w-full px-0.5 text-[13px] text-text-secondary" aria-hidden>
          {help(choice)}
        </p>
      )}
      {!p.engineOld && !dismissed && p.chat.unfinished !== undefined && (
        <div className="on-paper mt-6 flex w-max max-w-full items-center gap-2 text-[13.5px]">
          <p className="min-w-0 truncate text-text-primary">{s.unfinishedIdea(p.chat.unfinished)}</p>
          <Button size="sm" variant="secondary" onClick={p.chat.takeUp}>
            {s.goOn}
          </Button>
          <Button size="sm" variant="ghost" onClick={() => { p.chat.dismiss(); setDismissed(true); }}>
            {s.dismissIdea}
          </Button>
        </div>
      )}
      <RecentGrid manage={p.manage} recent={p.recent} posterOf={p.posterOf} now={p.now} onOpen={p.onOpen} />
    </PageFrame>
  );
}
