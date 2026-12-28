'use client';
// The right edge of the Chats panel: pull it to make the panel wider or
// narrower. The arrow keys do the same, a double click puts it back.
import { type KeyboardEvent, useCallback, useLayoutEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { CHATS_WIDTH, chatsWidth, keepChatsWidth } from '@/shared/state/rail';
import { useDragSize } from '@/shared/ui/useDragSize';

const { least, usual, most } = CHATS_WIDTH;
/** What the message box and the margins need beside it; --chats in app/paper.css says the same. */
const CHAT_ROOM = 590;
const STEP = 16;

export function ChatsEdge() {
  const edge = useRef<HTMLDivElement>(null);
  const room = useCallback(() => {
    const menu = edge.current === null ? 0 : Number.parseFloat(getComputedStyle(edge.current).getPropertyValue('--rail'));
    return Math.max(least, Math.min(most, window.innerWidth - menu - CHAT_ROOM));
  }, []);
  const { size, setSize, handleProps } = useDragSize(chatsWidth(), least, room);
  // Straight onto the window, so a drag redraws no list.
  useLayoutEffect(() => {
    edge.current?.closest<HTMLElement>('.win')?.style.setProperty('--chats-wide', `${size}px`);
    keepChatsWidth(size);
  }, [size]);
  const onKeyDown = (event: KeyboardEvent) => {
    const way = event.key === 'ArrowLeft' ? -STEP : event.key === 'ArrowRight' ? STEP : 0;
    if (way === 0) return;
    event.preventDefault();
    setSize((now) => Math.max(least, Math.min(room(), Math.min(room(), now) + way)));
  };
  return (
    <div
      ref={edge}
      role="separator"
      tabIndex={0}
      aria-orientation="vertical"
      aria-label={t().shell.chats.width}
      aria-valuemin={least}
      aria-valuemax={most}
      aria-valuenow={size}
      title={t().shell.chats.widthHint}
      className="chats-edge pull-edge right-0"
      onDoubleClick={() => setSize(usual)}
      onKeyDown={onKeyDown}
      {...handleProps}
    />
  );
}
