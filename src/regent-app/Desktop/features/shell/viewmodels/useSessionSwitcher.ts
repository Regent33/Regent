'use client';
// The Ctrl+Tab switcher: hold Ctrl, press Tab until the chat is picked, let go.
// Its list is the left rail's (useSessions), so nothing extra is fetched.
import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { useNavigationKey, useRouter } from '@/shared/infrastructure/router/adapter';
import { useActiveSession } from '@/shared/state/activeSession';
import { type SessionRow, sessionLabel, switcherList } from '@/features/shell/domain/sessionList';
import { type Switcher, press } from '@/features/shell/domain/switcherPress';
import { useSessions } from '@/features/shell/viewmodels/useSessions';

export interface SwitcherRow {
  readonly id: string;
  readonly label: string;
  /** The chat on screen now. */
  readonly here: boolean;
  readonly messages?: number;
}

export interface SessionSwitcherState {
  readonly rows: readonly SwitcherRow[];
  readonly query: string;
  readonly at: number;
  readonly setQuery: (query: string) => void;
  readonly pick: (id: string) => void;
  readonly cancel: () => void;
}

/** Undefined while it is closed. */
export function useSessionSwitcher(): SessionSwitcherState | undefined {
  const { sessions } = useSessions();
  const router = useRouter();
  const place = useNavigationKey();
  const here = useActiveSession();
  const [now, setNow] = useState<Switcher>();
  /** Chats opened in this window, latest first. */
  const visited = useRef<readonly string[]>([]);
  const before = useRef<Element | null>(null);
  const landing = useRef(false);
  const fallback = t().shell.chats.sessionFallback;

  useEffect(() => {
    if (here !== undefined) visited.current = [here, ...visited.current.filter((id) => id !== here)];
  }, [here]);

  // The chat just picked is on screen: type straight away.
  useEffect(() => {
    if (!landing.current) return;
    landing.current = false;
    document.querySelector<HTMLElement>('[data-composer] textarea')?.focus();
  }, [place]);

  const list = (query: string): readonly SessionRow[] => switcherList(sessions, visited.current, query, fallback);

  const cancel = () => {
    setNow(undefined);
    if (before.current instanceof HTMLElement) before.current.focus();
  };
  const pick = (id: string) => {
    if (id === here) return cancel();
    setNow(undefined);
    landing.current = true;
    router.push(`/?id=${encodeURIComponent(id)}`);
  };

  // Every render, so the keys always act on what is on screen. Capture phase:
  // Tab must not also reach the composer's command menu or the terminal.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.isComposing) return;
      const rows = list(now?.query ?? '');
      const next = press(now, e, rows.length, rows[0]?.id === here ? 1 : 0);
      if (next === undefined) return;
      // Something else is in front (Settings, a question, a call).
      if (now === undefined && document.querySelector('[aria-modal="true"]') !== null) return;
      e.preventDefault();
      e.stopPropagation();
      if (next === 'cancel') cancel();
      else if (next === 'open') pick(rows[now?.at ?? 0].id);
      else {
        if (now === undefined) before.current = document.activeElement;
        setNow(next);
      }
    };
    // Ctrl let go in another window is never heard here (Ctrl+Esc opens Start).
    const onBlur = () => {
      if (now !== undefined) cancel();
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('keyup', onKey, true);
    window.addEventListener('blur', onBlur);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('keyup', onKey, true);
      window.removeEventListener('blur', onBlur);
    };
  });

  if (now === undefined) return undefined;
  return {
    rows: list(now.query).map((session) => ({
      id: session.id,
      label: sessionLabel(session, fallback),
      here: session.id === here,
      messages: session.messageCount,
    })),
    query: now.query,
    at: now.at,
    setQuery: (query) => setNow({ query, at: 0, typing: true }),
    pick,
    cancel,
  };
}
