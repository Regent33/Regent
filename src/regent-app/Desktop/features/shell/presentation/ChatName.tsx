'use client';
// The field a chat's name turns into while you rename it, in its row or its
// tab. Enter or leaving it keeps the new name, Escape the old one.
import { useRef } from 'react';
import { t } from '@/shared/i18n/t';

export function ChatName({ name, onDone }: { name: string; onDone: (next?: string) => void }) {
  const left = useRef(false);
  const done = (text: string) => {
    if (left.current) return;
    left.current = true;
    const next = text.trim();
    onDone(next === '' || next === name ? undefined : next);
  };
  return (
    <input
      autoFocus
      defaultValue={name}
      aria-label={t().shell.chats.name}
      className="min-w-0 flex-1 bg-transparent text-text-primary outline-none"
      onFocus={(e) => e.currentTarget.select()}
      onBlur={(e) => done(e.currentTarget.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.code === 'Enter' && !e.nativeEvent.isComposing) done(e.currentTarget.value);
        if (e.code === 'Escape') done('');
      }}
    />
  );
}
