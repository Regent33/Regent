'use client';
// One chat in the Chats panel: its name and age. Under the pointer the age
// makes room for the menu (also a right-click).
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { JobSpinner } from '@/features/jobs/presentation/JobSpinner';
import { sessionLabel, shortAge, usedAt } from '@/features/shell/domain/sessionList';
import { ChatMenu, type Spot } from '@/features/shell/presentation/ChatMenu';
import { ChatName } from '@/features/shell/presentation/ChatName';
import { type SessionRow, useSessions } from '@/features/shell/viewmodels/useSessions';

export function ChatRow({ session, now, here, working, onOpen }: {
  session: SessionRow;
  now: number;
  /** The chat on screen. */
  here: boolean;
  /** A job this chat started is still running. */
  working: boolean;
  onOpen: () => void;
}) {
  const s = t().shell.chats;
  const { rename } = useSessions();
  const [menu, setMenu] = useState<Spot>();
  const [naming, setNaming] = useState(false);
  const label = sessionLabel(session, s.sessionFallback);
  const from = s.from[session.source as keyof typeof s.from];
  const messages = session.messageCount === undefined ? '' : ` (${session.messageCount} ${s.messages})`;

  return (
    <div
      className={`group relative flex h-8.25 items-center rounded-md text-[13.5px] ${
        here ? 'bg-sel font-[550] text-text-primary shadow-[inset_0_1px_0_var(--edge)]' : 'text-text-secondary hover:bg-hover hover:text-text-primary'
      }`}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        setMenu({ x: e.clientX, y: e.clientY });
      }}
    >
      {naming ? (
        <span className="flex min-w-0 flex-1 px-2.25">
          <ChatName
            name={session.title ?? ''}
            onDone={(next) => {
              if (next !== undefined) rename(session.id, next);
              setNaming(false);
            }}
          />
        </span>
      ) : (
        <button
          type="button"
          aria-current={here ? 'page' : undefined}
          title={label + messages + (from === undefined ? '' : `, ${from}`)}
          className="h-full min-w-0 flex-1 cursor-pointer truncate rounded-md pr-10 pl-2.25 text-left"
          onClick={onOpen}
        >
          {label}
        </button>
      )}
      <span className={`pointer-events-none absolute right-2.25 flex items-center text-xs font-normal tabular-nums group-focus-within:opacity-0 group-hover:opacity-0 ${here ? 'text-text-secondary' : 'text-text-tertiary'} ${menu === undefined ? '' : 'opacity-0'}`}>
        {working ? (
          <span title={t().jobs.working}>
            <JobSpinner />
            <span className="sr-only">{t().jobs.working}</span>
          </span>
        ) : (
          shortAge(usedAt(session), now)
        )}
      </span>
      <button
        type="button"
        aria-label={s.actions}
        title={s.actions}
        aria-haspopup="menu"
        aria-expanded={menu !== undefined}
        className={`absolute right-1 grid size-6 cursor-pointer place-items-center rounded-sm text-text-secondary hover:bg-hover hover:text-text-primary focus-visible:opacity-100 ${
          menu === undefined ? 'opacity-0 group-hover:opacity-100' : ''
        }`}
        onClick={(e) => {
          const box = e.currentTarget.getBoundingClientRect();
          setMenu({ x: box.left, y: box.bottom + 4 });
        }}
      >
        <span aria-hidden className="-mt-2 text-base leading-none">&hellip;</span>
      </button>
      <ChatMenu at={menu} session={session} onRename={() => setNaming(true)} onClose={() => setMenu(undefined)} />
    </div>
  );
}
