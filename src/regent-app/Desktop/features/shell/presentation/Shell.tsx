'use client';
// The window: the menu and the Chats panel at the left, tabs and a sheet of
// dotted paper with the page on it, one line of status under that. A call
// (`call`) lies on the same paper, over the page it was started from.
import { type ReactNode, useEffect, useLayoutEffect, useRef } from 'react';
import { usePathname, useRouter, useSearchParams } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { useActiveSession } from '@/shared/state/activeSession';
import { toggleFullScreen } from '@/shared/state/fullScreen';
import { toggleRail, useChatsOpen, useRailOpen } from '@/shared/state/rail';
import { DotPaper } from '@/shared/ui/dots/DotPaper';
import { paper } from '@/shared/ui/dots/paper';
import { Guard } from '@/shared/ui/Guard';
import { SidebarIcon } from '@/shared/ui/iconsShell';
import { ChatsEdge } from '@/features/shell/presentation/ChatsEdge';
import { ChatsPanel } from '@/features/shell/presentation/ChatsPanel';
import { NavRail } from '@/features/shell/presentation/NavRail';
import { ShellButton } from '@/features/shell/presentation/ShellButton';
import { ShellPopups } from '@/features/shell/presentation/ShellPopups';
import { StatusBar } from '@/features/shell/presentation/StatusBar';
import { TabStrip } from '@/features/shell/presentation/TabStrip';

/** As long as the panels' glide in app/paper.css, and a little. */
const SLIDE_MS = 340;
/** Beside the paper, in px. */
const GAP = 8;

/** Glides the panels when one opens or closes, and only then. */
function useSlide(rail: boolean, chats: boolean) {
  const win = useRef<HTMLDivElement>(null);
  const was = useRef([rail, chats]);
  useLayoutEffect(() => {
    const el = win.current;
    if (el === null || (was.current[0] === rail && was.current[1] === chats)) return undefined;
    was.current = [rail, chats];
    el.dataset.sliding = '';
    const wide = (panel: string) => el.querySelector<HTMLElement>(panel)?.offsetWidth ?? 0;
    // The columns and the gap of app/paper.css, as they will stand.
    const left = rail ? wide('.rail') + (chats ? wide('.chats') + GAP : 0) : GAP;
    paper.glide(el.clientWidth - GAP - left);
    const stand = () => {
      delete el.dataset.sliding;
      paper.glide();
    };
    const id = window.setTimeout(stand, SLIDE_MS);
    return () => {
      window.clearTimeout(id);
      paper.glide();
    };
  }, [rail, chats]);
  return win;
}

export function Shell({ children, call }: { children: ReactNode; call?: ReactNode }) {
  const s = t().shell.rail;
  const path = usePathname();
  const router = useRouter();
  const asked = useSearchParams().get('id');
  const active = useActiveSession();
  const rail = useRailOpen();
  const calling = call !== undefined;
  const chat = calling || path !== '/' ? undefined : (asked ?? active ?? null);
  const chats = useChatsOpen() && chat !== undefined;
  const win = useSlide(rail, chats);

  // Ctrl/⌘ N and B work from the message box too: with a modifier they type nothing.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'F11') {
        e.preventDefault();
        if (!e.repeat) toggleFullScreen();
        return;
      }
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return;
      const pressed = e.key.toLowerCase();
      if (pressed === 'n') router.push('/');
      else if (pressed === 'b') toggleRail();
      else return;
      e.preventDefault();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [router]);

  return (
    <div
      ref={win}
      data-rail={rail ? 'on' : 'off'}
      data-chats={chats ? 'on' : 'off'}
      className="win relative h-screen overflow-clip text-[13.5px] text-text-primary"
    >
      <ShellButton
        label={rail ? s.hide : s.show}
        hint={`${rail ? s.hide : s.show} (Ctrl B)`}
        aria-expanded={rail}
        className="rail-toggle absolute! top-1.25 left-2 z-10 max-[1180px]:left-3.25"
        onClick={toggleRail}
      >
        <SidebarIcon className="size-4.25" />
      </ShellButton>
      <NavRail />
      <div className="drawer">
        <ChatsPanel />
        <ChatsEdge />
      </div>
      <main className="col-start-3 grid min-h-0 min-w-0 grid-rows-[40px_minmax(0,1fr)_28px]">
        <TabStrip chat={chat} />
        <DotPaper className="paper rounded-2xl">
          {/* Its place, scroll and half-typed message stay while a call lies over it. */}
          <div key={path} inert={calling} className={`pop-page absolute inset-0 overflow-x-hidden overflow-y-auto ${calling ? 'invisible' : ''}`}>
            <Guard>{children}</Guard>
          </div>
          {calling && <Guard>{call}</Guard>}
        </DotPaper>
        <StatusBar />
      </main>
      <ShellPopups />
    </div>
  );
}
