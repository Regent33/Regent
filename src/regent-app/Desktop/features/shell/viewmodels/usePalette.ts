'use client';
// The search over everything: ⌘K/Ctrl+K toggles, Esc closes, focus returns to
// the element that had it. It finds pages, settings and chats, the chats also by
// what was said in them. The open/close bit lives in the overlays store; this
// hook owns the words, the choice and the focus.
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useRouter } from '@/shared/infrastructure/router/adapter';
import { t } from '@/shared/i18n/t';
import { closeButler, toggleButler, useButlerOpen } from '@/shared/state/butler';
import { findInChat } from '@/shared/state/findInChat';
import { close as closeOverlay, open as openOverlay, toggle as toggleOverlay, useCurrentOverlay } from '@/shared/state/overlays';
import { showChats } from '@/shared/state/rail';
import { chatHref, lastChat } from '@/shared/state/tabs';
import { findPages } from '@/features/settings/presentation/sections';
import { type Part, foundChats, wordsToFind } from '@/features/shell/domain/chatSearch';
import { sessionLabel } from '@/features/shell/domain/sessionList';
import { useChatHits } from '@/features/shell/viewmodels/useChatHits';
import { useSessions } from '@/features/shell/viewmodels/useSessions';

export interface PaletteAction {
  readonly id: string;
  readonly label: string;
  /** What was said, for a chat found by its messages. */
  readonly said?: readonly Part[];
  readonly run: () => void;
}

export interface PaletteState {
  readonly open: boolean;
  readonly query: string;
  readonly selected: number;
  readonly filtered: readonly PaletteAction[];
  /** From here on the finds are chats. */
  readonly chatsFrom: number;
  readonly setQuery: (q: string) => void;
  readonly close: () => void;
  readonly onKeyDown: (e: React.KeyboardEvent) => void;
}

/** Chats shown for one search. */
const MOST = 8;

export function usePalette(): PaletteState {
  const router = useRouter();
  const open = useCurrentOverlay() === 'palette';
  const calling = useButlerOpen();
  const [query, setWords] = useState('');
  const [selected, setSelected] = useState(0);
  const restoreFocus = useRef<HTMLElement | null>(null);
  const wasOpen = useRef(false);
  const { sessions } = useSessions();
  const hits = useChatHits(open ? query : '');

  const close = useCallback(() => closeOverlay(), []);
  const setQuery = useCallback((words: string) => {
    setWords(words);
    setSelected(0);
  }, []);

  // The menu's own words, in its order.
  const pages = useMemo<PaletteAction[]>(() => {
    const s = t().shell.rail;
    const go = (href: string) => () => {
      closeButler();
      router.push(href);
    };
    const chats = () => {
      go(lastChat())();
      showChats(true);
    };
    return [
      { id: 'new-chat', label: t().shell.chats.newChat, run: go('/') },
      { id: 'chats', label: s.chats, run: chats },
      { id: 'create', label: s.create, run: go('/create') },
      { id: 'profiles', label: s.profiles, run: go('/profiles') },
      { id: 'agents', label: s.agents, run: go('/agents') },
      { id: 'kanban', label: s.kanban, run: go('/kanban') },
      { id: 'skills', label: s.skills, run: () => openOverlay('skills') },
      { id: 'messaging', label: s.messaging, run: go('/messaging') },
      { id: 'schedule', label: s.schedule, run: go('/cron') },
      { id: 'artifacts', label: s.artifacts, run: go('/artifacts') },
      { id: 'graph', label: s.graph, run: go('/graph') },
      { id: 'butler', label: s.butler, run: () => !calling && toggleButler() },
      { id: 'settings', label: s.settings, run: () => openOverlay('settings') },
    ];
  }, [router, calling]);

  const { filtered, chatsFrom } = useMemo(() => {
    const words = query.trim().toLowerCase();
    if (words === '') return { filtered: pages, chatsFrom: pages.length };
    const { sections } = t().settings;
    const found = [
      ...pages.filter((page) => page.label.toLowerCase().includes(words)),
      ...findPages(words, (id) => sections[id]).flat().map(({ id }): PaletteAction => ({
        id: `settings-${id}`,
        label: `${t().shell.rail.settings}: ${sections[id]}`,
        run: () => openOverlay('settings', id),
      })),
    ];
    const fallback = t().shell.chats.sessionFallback;
    const chats = foundChats(sessions, query, hits, fallback, MOST).map(({ session, said, snippet }): PaletteAction => ({
      id: session.id,
      label: sessionLabel(session, fallback),
      said,
      run: () => {
        if (snippet !== undefined) findInChat(session.id, wordsToFind(query, snippet));
        closeButler();
        router.push(chatHref(session.id));
      },
    }));
    return { filtered: [...found, ...chats], chatsFrom: found.length };
  }, [pages, query, sessions, hits, router]);

  // ⌘K/Ctrl+K toggles the palette overlay from anywhere.
  useEffect(() => {
    const onGlobalKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        toggleOverlay('palette');
      }
    };
    window.addEventListener('keydown', onGlobalKey);
    return () => window.removeEventListener('keydown', onGlobalKey);
  }, []);

  // Focus + input reset ride the open bit, so every close path (Esc, scrim,
  // ⌘K, running an action) restores focus and clears the query consistently.
  useEffect(() => {
    if (open && !wasOpen.current) {
      restoreFocus.current = document.activeElement as HTMLElement | null;
    } else if (!open && wasOpen.current) {
      setQuery('');
      restoreFocus.current?.focus();
      restoreFocus.current = null;
    }
    wasOpen.current = open;
  }, [open, setQuery]);

  const onKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (e.nativeEvent.isComposing) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        close();
      } else if (e.key === 'ArrowDown') {
        e.preventDefault();
        setSelected((i) => Math.min(i + 1, filtered.length - 1));
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setSelected((i) => Math.max(i - 1, 0));
      } else if (e.key === 'Enter') {
        e.preventDefault();
        const action = filtered[selected];
        if (action) {
          // Closed first: opening Settings from here must not be undone.
          close();
          action.run();
        }
      }
    },
    [close, filtered, selected],
  );

  return { open, query, selected, filtered, chatsFrom, setQuery, close, onKeyDown };
}
