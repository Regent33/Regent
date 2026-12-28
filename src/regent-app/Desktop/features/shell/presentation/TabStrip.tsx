'use client';
// The row over the paper: your open chats as tabs, running jobs, the chat's
// files and the window's buttons. The rest of it moves the window.
import { useEffect } from 'react';
import { t } from '@/shared/i18n/t';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { showFiles, useFilesOpen } from '@/shared/state/filesPanel';
import { useAppFull } from '@/shared/state/fullScreen';
import { showChats, useChatsOpen, useRailOpen } from '@/shared/state/rail';
import { chatHref, closeTab, showTab, useTabs } from '@/shared/state/tabs';
import { CodeIcon, PlusIcon } from '@/shared/ui/icons';
import { ShowPanelIcon } from '@/shared/ui/iconsShell';
import { JobChip } from '@/features/jobs/presentation/JobChip';
import { sessionLabel } from '@/features/shell/domain/sessionList';
import { ChatTab } from '@/features/shell/presentation/ChatTab';
import { ShellButton } from '@/features/shell/presentation/ShellButton';
import { WindowButtons } from '@/features/shell/presentation/WindowButtons';
import { useSessions } from '@/features/shell/viewmodels/useSessions';

/** `chat`: the chat on screen; null for a new one, undefined on another page. */
export function TabStrip({ chat }: { chat: string | null | undefined }) {
  const s = t().shell.titlebar;
  const router = useRouter();
  const { sessions } = useSessions();
  const files = useFilesOpen();
  const chatsOpen = useChatsOpen();
  const railOpen = useRailOpen();
  const here = chat ?? undefined;
  // In full screen there is nowhere to move the window to.
  const handle = useAppFull() ? undefined : true;
  useEffect(() => {
    if (here !== undefined) showTab(here);
  }, [here]);
  // A chat deleted elsewhere loses its tab.
  const tabs = useTabs()
    .map((id) => ({ id, session: sessions.find((row) => row.id === id) }))
    .filter(({ id, session }) => id === here || session !== undefined);
  const close = (id: string) => {
    const next = closeTab(id);
    if (id === here) router.push(chatHref(next));
  };

  return (
    <div data-tauri-drag-region={handle} className="strip flex min-w-0 items-end">
      {chat !== undefined && (
        <>
          {!chatsOpen && railOpen && (
            <ShellButton label={t().shell.chats.show} className="mr-3 mb-0.5 ml-1" onClick={() => showChats(true)}>
              <ShowPanelIcon className="size-4.25" />
            </ShellButton>
          )}
          {chat === null && (
            <ChatTab
              on
              first
              label={s.newChat}
              onClose={tabs.length === 0 ? undefined : () => router.push(chatHref(tabs[tabs.length - 1]!.id))}
            />
          )}
          {tabs.map(({ id, session }, i) => (
            <ChatTab
              key={id}
              first={i === 0 && chat !== null}
              session={session}
              label={session === undefined ? s.newChat : sessionLabel(session, t().shell.chats.sessionFallback)}
              on={id === here}
              onOpen={() => id !== here && router.push(chatHref(id))}
              onClose={() => close(id)}
            />
          ))}
          {chat !== null && (
            <ShellButton label={s.newChat} hint={`${s.newChat} (Ctrl N)`} className="mb-0.5 ml-1" onClick={() => router.push('/')}>
              <PlusIcon className="size-4.25" />
            </ShellButton>
          )}
        </>
      )}
      <span data-tauri-drag-region={handle} className="min-w-4 flex-1 self-stretch" />
      <JobChip />
      {chat !== undefined && (
        <ShellButton
          label={s.files}
          aria-pressed={files}
          className={`mb-0.5 ml-1 ${files ? 'bg-sel text-text-primary' : ''}`}
          onClick={() => showFiles(!files)}
        >
          <CodeIcon className="size-4.5" />
        </ShellButton>
      )}
      <WindowButtons />
    </div>
  );
}
