'use client';
// The find bar over the open chat (Ctrl+F). It floats above the messages, so
// opening it moves nothing, and it appears at once: a key opened it.
import type { RefObject } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon, CloseIcon, SearchIcon } from '@/shared/ui/icons';
import { type ChatFind as Find, useChatFind } from '@/features/chat/viewmodels/useChatFind';

export function ChatFind({ view, hold, sessionId }: { view: RefObject<HTMLElement | null>; hold: (held: boolean) => void; sessionId: string | undefined }) {
  const find = useChatFind(view, hold, sessionId);
  return find.open ? <FindBar find={find} /> : null;
}

const STEP: Record<string, 1 | -1> = { ArrowDown: 1, ArrowUp: -1 };

export function FindBar({ find }: { find: Find }) {
  const s = t().chat.find;
  const none = find.count === 0;
  return (
    <div
      role="search"
      className="absolute left-1/2 top-3 z-20 flex h-10 w-88 max-w-[calc(100%-1.5rem)] -translate-x-1/2 items-center gap-0.5 pop-sheet rounded-xl pl-3 pr-1 text-text-tertiary"
    >
      <SearchIcon className="size-3.5 shrink-0" />
      <input
        ref={find.input}
        autoFocus
        value={find.query}
        placeholder={s.label}
        aria-label={s.label}
        className="mx-1.5 min-w-0 flex-1 bg-transparent text-sm text-text-primary outline-none placeholder:text-text-tertiary"
        onChange={(e) => find.setQuery(e.target.value)}
        onKeyDown={(e) => {
          const step = e.key === 'Enter' ? (e.shiftKey ? -1 : 1) : STEP[e.key];
          if (step === undefined || e.nativeEvent.isComposing) return;
          e.preventDefault();
          find.go(step);
        }}
      />
      <span role="status" className="shrink-0 px-1 text-xs tabular-nums">
        {find.query.trim() === '' ? '' : none ? s.none : s.position(find.current + 1, find.count)}
      </span>
      <Button variant="ghost" size="iconSm" aria-label={s.previous} title={s.previous} disabled={none} onClick={() => find.go(-1)}>
        <ChevronDownIcon className="size-3.5 rotate-180" />
      </Button>
      <Button variant="ghost" size="iconSm" aria-label={s.next} title={s.next} disabled={none} onClick={() => find.go(1)}>
        <ChevronDownIcon className="size-3.5" />
      </Button>
      <Button variant="ghost" size="iconSm" aria-label={s.close} title={s.close} onClick={find.close}>
        <CloseIcon className="size-3.5" />
      </Button>
    </div>
  );
}
