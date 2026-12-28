'use client';
// Which old chats to copy: all, a project, or single ones; the search and the
// time make the list shorter first. Nothing is ticked until somebody ticks it.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { SearchField } from '@/shared/ui/SearchField';
import { Segmented } from '@/shared/ui/Segmented';
import { ChevronRightIcon } from '@/shared/ui/iconsShell';
import { dayText } from '@/shared/utils/when';
import { chatsThatFit, isFresh, type OldChat, type Project, toggled, toProjects } from '@/features/settings/domain/chatImport';

const DAYS = { any: undefined, week: 7, month: 30, year: 365 } as const;
type Since = keyof typeof DAYS;
/** Chats of one project shown at a time. */
const SHOWN = 50;

const freshIds = (chats: readonly OldChat[]): string[] => chats.filter(isFresh).map((c) => c.id);

function Tick({ label, ids, picked, onPick }: {
  label: string;
  ids: readonly string[];
  picked: ReadonlySet<string>;
  onPick: (ids: readonly string[]) => void;
}) {
  const on = ids.filter((id) => picked.has(id)).length;
  return (
    <input
      type="checkbox"
      aria-label={label}
      className="size-4 shrink-0 cursor-pointer accent-accent-fill focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent disabled:cursor-default disabled:opacity-50"
      checked={ids.length > 0 && on === ids.length}
      disabled={ids.length === 0}
      ref={(box) => {
        if (box !== null) box.indeterminate = on > 0 && on < ids.length;
      }}
      onChange={() => onPick(ids)}
    />
  );
}

function ProjectRows({ project, now, picked, onPick }: {
  project: Project;
  now: Date;
  picked: ReadonlySet<string>;
  onPick: (ids: readonly string[]) => void;
}) {
  const s = t().settings.importChats;
  const [open, setOpen] = useState(false);
  const [shown, setShown] = useState(SHOWN);
  const { chats, name, path } = project;
  const ids = freshIds(chats);
  const hidden = chats.length - shown;
  return (
    <li>
      <div className="flex h-9 items-center gap-2.5 rounded-md px-2.5 hover:bg-hover">
        <Tick label={name} ids={ids} picked={picked} onPick={onPick} />
        <button
          type="button"
          aria-expanded={open}
          title={path ?? name}
          aria-label={open ? s.hideProject(name) : s.showProject(name)}
          className="flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 text-left"
          onClick={() => setOpen(!open)}
        >
          <span className="min-w-0 truncate text-[13.5px] font-[550] text-text-primary">{name}</span>
          <span className="flex-1" />
          <span className="shrink-0 text-xs text-text-tertiary tabular-nums">{s.fresh(ids.length, chats.length)}</span>
          <ChevronRightIcon className={`size-3 shrink-0 text-text-tertiary transition-transform ${open ? 'rotate-90' : ''}`} />
        </button>
      </div>
      {open && (
        <ul className="mb-1 ml-6.5">
          {chats.slice(0, shown).map((chat) => (
            <li key={chat.id}>
              <label className={`flex h-8 items-center gap-2.5 rounded-md px-2.5 ${isFresh(chat) ? 'cursor-pointer hover:bg-hover' : ''}`}>
                <Tick label={chat.title} ids={freshIds([chat])} picked={picked} onPick={onPick} />
                <span title={chat.title} className="min-w-0 flex-1 truncate text-[13px] text-text-secondary">{chat.title}</span>
                <span className="shrink-0 text-xs text-text-tertiary">{s.states[chat.state]}</span>
                <span className="w-24 shrink-0 text-right text-xs text-text-tertiary tabular-nums">{dayText(new Date(chat.usedAt), now)}</span>
              </label>
            </li>
          ))}
          {hidden > 0 && (
            <Button variant="text" size="sm" onClick={() => setShown(shown + SHOWN)}>
              {s.more(Math.min(hidden, SHOWN))}
            </Button>
          )}
        </ul>
      )}
    </li>
  );
}

export function ImportChatList({ chats, onCopy, onClose, now = new Date() }: {
  chats: readonly OldChat[];
  onCopy: (ids: readonly string[]) => void;
  onClose: () => void;
  now?: Date;
}) {
  const s = t().settings.importChats;
  const [query, setQuery] = useState('');
  const [since, setSince] = useState<Since>('any');
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const days = DAYS[since];
  const fitting = chatsThatFit(chats, query, days === undefined ? 0 : now.getTime() - days * 86_400_000);
  const fresh = freshIds(fitting);
  // What is ticked and out of sight now would be copied unseen.
  const ids = fresh.filter((id) => picked.has(id));
  const pick = (some: readonly string[]) => setPicked(toggled(picked, some));

  return (
    <div className="mt-3">
      <div className="flex flex-wrap items-center gap-2">
        <SearchField className="min-w-48 flex-1" label={s.find} placeholder={s.find} value={query} onChange={(e) => setQuery(e.target.value)} />
        <Segmented<Since>
          label={s.since}
          value={since}
          onChange={setSince}
          options={[
            { id: 'any', label: s.sinceAny },
            { id: 'week', label: s.sinceWeek },
            { id: 'month', label: s.sinceMonth },
            { id: 'year', label: s.sinceYear },
          ]}
        />
      </div>
      {fitting.length === 0 ? (
        <p className="px-2.5 py-4 text-[13px] text-text-secondary">{s.nothingFits}</p>
      ) : (
        <>
          <label className="mt-2 flex h-9 cursor-pointer items-center gap-2.5 px-2.5">
            <Tick label={s.everything} ids={fresh} picked={picked} onPick={pick} />
            <span className="flex-1 text-[13.5px] text-text-primary">{fresh.length === 0 ? s.allHere : s.everything}</span>
            <span className="text-xs text-text-tertiary tabular-nums">{s.fresh(fresh.length, fitting.length)}</span>
          </label>
          <ul className="soft-ends max-h-80 overflow-y-auto border-t border-stroke-tertiary pt-1">
            {toProjects(fitting, s.noProject).map((project) => (
              <ProjectRows key={project.path ?? ''} project={project} now={now} picked={picked} onPick={pick} />
            ))}
          </ul>
        </>
      )}
      <div className="mt-3 flex items-center gap-2">
        <Button size="sm" disabled={ids.length === 0} onClick={() => onCopy(ids)}>
          {s.copy(ids.length)}
        </Button>
        <Button size="sm" variant="ghost" onClick={onClose}>{s.close}</Button>
      </div>
    </div>
  );
}
