'use client';
// What one can do with a chat, from its row or its tab: a small menu at the
// pointer. Delete asks once more in place.
import { type ReactNode, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { revealItemInDir } from '@tauri-apps/plugin-opener';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { copyText } from '@/shared/infrastructure/clipboard';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { useActiveSession } from '@/shared/state/activeSession';
import { chatHref, closeTab } from '@/shared/state/tabs';
import { CopyIcon, DownloadIcon, PinIcon, TrashIcon } from '@/shared/ui/icons';
import { ArchiveIcon, PencilIcon } from '@/shared/ui/iconsShell';
import { MenuGlide } from '@/shared/ui/MenuGlide';
import { menuStep } from '@/shared/ui/menuStep';
import { usePresence } from '@/shared/ui/usePresence';
import { type SessionRow, useSessions } from '@/features/shell/viewmodels/useSessions';

export interface Spot {
  readonly x: number;
  readonly y: number;
}
const [WIDTH, HEIGHT] = [192, 222];

async function exportSession(id: string): Promise<void> {
  // The deacon writes the transcript into $REGENT_HOME/artifacts/exports and
  // we reveal the file: a download link does nothing in the embedded webview.
  const r = await deaconRequest('session.export', { session_id: id });
  if (!r.ok) return;
  const path = (r.value as { path?: string }).path;
  if (path !== undefined) await revealItemInDir(path);
}

export function ChatMenu({ at, session, onRename, onClose }: {
  /** Where it opens. Undefined: closed. */
  at: Spot | undefined;
  session: SessionRow;
  onRename: () => void;
  onClose: () => void;
}) {
  const { shown, closing } = usePresence(at);
  if (shown === undefined) return null;
  return createPortal(
    <Menu at={shown} closing={closing} session={session} onRename={onRename} onClose={onClose} />,
    document.body,
  );
}

function Menu({ at, closing, session, onRename, onClose }: {
  at: Spot;
  closing: boolean;
  session: SessionRow;
  onRename: () => void;
  onClose: () => void;
}) {
  const s = t().shell.chats;
  const router = useRouter();
  const here = useActiveSession() === session.id;
  const { togglePin, toggleArchive, remove } = useSessions();
  const [sure, setSure] = useState(false);
  const menu = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const before = document.activeElement;
    const el = menu.current;
    el?.querySelector('button')?.focus({ preventScroll: true });
    const onPress = (e: PointerEvent) => {
      if (!menu.current?.contains(e.target as Node)) onClose();
    };
    const onKey = (e: KeyboardEvent) => {
      const rows = [...(menu.current?.querySelectorAll('button') ?? [])];
      const next = menuStep(e.key, rows.indexOf(document.activeElement as HTMLButtonElement), rows.length);
      if (e.key === 'Escape') {
        onClose();
        if (before instanceof HTMLElement) before.focus();
      } else if (next !== undefined) rows[next]?.focus();
      else return;
      e.preventDefault();
      e.stopPropagation();
    };
    document.addEventListener('pointerdown', onPress, true);
    document.addEventListener('keydown', onKey, true);
    window.addEventListener('blur', onClose);
    return () => {
      document.removeEventListener('pointerdown', onPress, true);
      document.removeEventListener('keydown', onKey, true);
      window.removeEventListener('blur', onClose);
      // Give the focus back, unless the item sent it somewhere (Rename).
      const lost = document.activeElement === document.body || el?.contains(document.activeElement);
      if (lost && before instanceof HTMLElement) before.focus();
    };
    // Once per opening: the handlers only read refs and the first onClose.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const item = (icon: ReactNode, label: string, act: () => void, look = 'text-text-secondary hover:text-text-primary') => (
    <button
      type="button"
      role="menuitem"
      className={`relative flex h-8.25 w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left text-[13px] font-medium outline-none focus-visible:bg-hover ${look}`}
      // Not on the second half of a double click: "Delete for good?" is in the same spot.
      onClick={(e) => { if (e.detail < 2) act(); }}
    >
      {icon}
      {label}
    </button>
  );
  const then = (act: () => void) => () => {
    act();
    onClose();
  };

  return (
    <div
      ref={menu}
      role="menu"
      aria-label={s.actions}
      data-closing={closing || undefined}
      className="pop-menu pop-sheet fixed z-[60] w-48 origin-top-left rounded-2xl p-1.5"
      style={{ left: Math.min(at.x, innerWidth - WIDTH - 8), top: Math.min(at.y, innerHeight - HEIGHT - 8) }}
    >
      <MenuGlide />
      {item(<PencilIcon />, s.rename, then(onRename))}
      {item(<PinIcon />, session.pinned ? s.unpin : s.pin, then(() => togglePin(session.id)))}
      {item(<CopyIcon />, s.copyId, then(() => void copyText(session.id)))}
      {item(<DownloadIcon />, s.export, then(() => void exportSession(session.id)))}
      <hr className="mx-2.5 my-1 border-stroke-tertiary" />
      {item(<ArchiveIcon />, session.archived ? s.unarchive : s.archive, then(() => toggleArchive(session.id)))}
      {item(
        <TrashIcon />,
        sure ? s.deleteConfirm : s.delete,
        sure
          ? then(() => {
              remove(session.id);
              const next = closeTab(session.id);
              if (here) router.push(chatHref(next));
            })
          : () => setSure(true),
        'text-danger',
      )}
    </div>
  );
}
