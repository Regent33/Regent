'use client';
// The Chats panel: what you pinned, today's chats and the earlier ones, a
// search, and the archive behind the last row. It slides away under the menu
// (app/paper.css) and only stands beside a chat.
import { Fragment, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { useActiveSession } from '@/shared/state/activeSession';
import { findInChat } from '@/shared/state/findInChat';
import { showChats } from '@/shared/state/rail';
import { chatHref } from '@/shared/state/tabs';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { ArrowLeftIcon, SearchIcon } from '@/shared/ui/icons';
import { ArchiveIcon, HidePanelIcon, NewChatIcon } from '@/shared/ui/iconsShell';
import { useRunningParents } from '@/features/jobs/viewmodels/useJobs';
import { wordsToFind } from '@/features/shell/domain/chatSearch';
import { type SessionRow, chatGroups, chatMatches } from '@/features/shell/domain/sessionList';
import { ChatRow } from '@/features/shell/presentation/ChatRow';
import { ShellButton } from '@/features/shell/presentation/ShellButton';
import { useChatHits } from '@/features/shell/viewmodels/useChatHits';
import { useSessions } from '@/features/shell/viewmodels/useSessions';

/** Earlier chats shown at a time: an import can bring hundreds of old ones. */
const ROOM = 100;

function Skeleton() {
  return (
    <div role="status" aria-label={t().ui.loading} className="grid gap-1 pt-3">
      {[62, 78, 48, 70, 55].map((width) => (
        <span key={width} className="flex h-8.25 items-center px-2.25">
          <span className="h-2.5 rounded-full bg-hover motion-safe:animate-pulse" style={{ width: `${width}%` }} />
        </span>
      ))}
    </div>
  );
}

export function ChatsPanel() {
  const s = t().shell.chats;
  const router = useRouter();
  const { sessions, loading, error } = useSessions();
  const here = useActiveSession();
  const working = useRunningParents();
  const [query, setQuery] = useState<string>();
  const [archive, setArchive] = useState(false);
  const [room, setRoom] = useState(ROOM);
  const now = Date.now();

  // By its name, or by what was said in it: then it opens at those words.
  const hits = useChatHits(query ?? '');
  const named = (session: SessionRow) => chatMatches(session, query ?? '', s.sessionFallback);
  const found = sessions.filter((session) => named(session) || hits.has(session.id));
  const openChat = (session: SessionRow) => {
    const said = hits.get(session.id);
    if (said !== undefined && !named(session)) findInChat(session.id, wordsToFind(query ?? '', said));
    router.push(chatHref(session.id));
  };
  const { pinned, today, earlier, archived } = chatGroups(found, now);
  const groups = archive
    ? [{ label: undefined, rows: archived }]
    : [{ label: s.pinned, rows: pinned }, { label: s.today, rows: today }, { label: s.earlier, rows: earlier }];
  const shown = groups.filter(({ rows }) => rows.length > 0);
  const searching = (query ?? '').trim() !== '';
  const none = searching ? s.noMatches : archive ? s.noArchived : s.empty;

  return (
    <section aria-label={s.title} className="chats my-2 mr-2 flex min-h-0 flex-col overflow-hidden rounded-2xl px-2">
      <header className="flex shrink-0 items-center gap-0.5 pt-2.75 pb-1.5 pl-2.25">
        <h2 className="flex-1 truncate text-[17px] font-[640] tracking-[-0.012em]">{archive ? s.archived : s.title}</h2>
        <ShellButton label={s.hide} onClick={() => showChats(false)}>
          <HidePanelIcon className="size-4.25" />
        </ShellButton>
        <ShellButton
          label={s.find}
          aria-expanded={query !== undefined}
          className={query === undefined ? '' : 'bg-sel text-text-primary'}
          onClick={() => setQuery(query === undefined ? '' : undefined)}
        >
          <SearchIcon className="size-4.25" />
        </ShellButton>
        <ShellButton label={s.newChat} hint={`${s.newChat} (Ctrl N)`} onClick={() => router.push('/')}>
          <NewChatIcon className="size-4.25" />
        </ShellButton>
      </header>
      {query !== undefined && (
        <input
          autoFocus
          type="search"
          aria-label={s.find}
          placeholder={s.findPlaceholder}
          value={query}
          className="mx-1 mt-1 h-8.25 shrink-0 rounded-md bg-well px-2.5 text-[13.5px] outline-none placeholder:text-text-tertiary focus:shadow-[inset_0_0_0_1px_var(--accent)]"
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.code !== 'Escape') return;
            e.stopPropagation();
            setQuery(undefined);
          }}
        />
      )}
      <div className="soft-ends -mx-2 [--soft-bar:0px] min-h-0 flex-1 overflow-y-auto px-2 [scrollbar-width:none]">
        {loading && <Skeleton />}
        {error !== undefined && <ErrorState compact description={error} />}
        {!loading && error === undefined && shown.length === 0 && (
          <p className="px-2.25 pt-3 text-[13px] text-text-secondary">{none}</p>
        )}
        {shown.map(({ label, rows }) => (
          <Fragment key={label ?? 'archive'}>
            {label !== undefined && <h3 className="px-2.25 pt-3.25 pb-1.25 text-xs font-[550] text-text-tertiary">{label}</h3>}
            {rows.slice(0, room).map((session) => (
              <ChatRow
                key={session.id}
                session={session}
                now={now}
                here={session.id === here}
                working={working.has(session.id)}
                onOpen={() => openChat(session)}
              />
            ))}
            {rows.length > room && (
              <Button variant="text" size="sm" onClick={() => setRoom(room + ROOM)}>{s.older}</Button>
            )}
          </Fragment>
        ))}
      </div>
      <button
        type="button"
        className="mt-1.5 mb-2 flex h-8.25 shrink-0 cursor-pointer items-center gap-2.25 rounded-md px-2.25 text-left text-[13.5px] text-text-secondary hover:bg-hover hover:text-text-primary"
        onClick={() => setArchive(!archive)}
      >
        {archive ? <ArrowLeftIcon className="size-4.25" /> : <ArchiveIcon className="size-4.25" />}
        <span className="flex-1">{archive ? s.back : s.archived}</span>
        {!archive && archived.length > 0 && <span className="text-xs text-text-tertiary tabular-nums">{archived.length}</span>}
      </button>
    </section>
  );
}
