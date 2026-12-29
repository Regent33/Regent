'use client';
// One open chat over the paper. A double click renames it, a middle click
// closes it, a right click opens its menu.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { CloseIcon } from '@/shared/ui/icons';
import { ChatMenu, type Spot } from '@/features/shell/presentation/ChatMenu';
import { ChatName } from '@/features/shell/presentation/ChatName';
import { type SessionRow, useSessions } from '@/features/shell/viewmodels/useSessions';

export function ChatTab({ session, label, on, first, onOpen, onClose }: {
  /** Undefined for a chat that has no first message yet. */
  session?: SessionRow;
  label: string;
  /** The tab you are on. */
  on: boolean;
  /** The one at the paper's corner. */
  first: boolean;
  onOpen?: () => void;
  /** Undefined when there is nothing behind it. */
  onClose?: () => void;
}) {
  const { rename } = useSessions();
  const [menu, setMenu] = useState<Spot>();
  const [naming, setNaming] = useState(false);
  return (
    <div
      data-first={first || undefined}
      className={`relative flex h-8 max-w-50 min-w-0 items-center gap-1.25 rounded-t-[10px] pr-2 text-[12.5px] font-medium ${
        on ? 'tab-on bg-paper text-text-primary' : 'text-text-secondary hover:text-text-primary'
      } ${onClose === undefined ? 'pr-3.25' : ''}`}
      onAuxClick={(e) => e.button === 1 && onClose?.()}
      onContextMenu={(e) => {
        if (session === undefined) return;
        e.preventDefault();
        e.stopPropagation();
        setMenu({ x: e.clientX, y: e.clientY });
      }}
    >
      {naming && session !== undefined ? (
        <span className="flex min-w-24 pl-3.25">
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
          aria-current={on ? 'page' : undefined}
          title={label}
          className="h-full min-w-0 cursor-pointer truncate rounded-t-[10px] pl-3.25"
          onClick={onOpen}
          onDoubleClick={() => session !== undefined && setNaming(true)}
        >
          {label}
        </button>
      )}
      {onClose !== undefined && (
        <button
          type="button"
          aria-label={t().shell.titlebar.closeTab(label)}
          className="grid size-5 shrink-0 cursor-pointer place-items-center rounded-sm text-text-tertiary hover:bg-hover hover:text-text-primary"
          onClick={onClose}
        >
          <CloseIcon className="size-3.25" />
        </button>
      )}
      {session !== undefined && (
        <ChatMenu at={menu} session={session} onRename={() => setNaming(true)} onClose={() => setMenu(undefined)} />
      )}
    </div>
  );
}
