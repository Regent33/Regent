'use client';
// A sent message, open for changes. Enter sends, Shift+Enter starts a new line,
// Esc leaves it as it was.
import { useLayoutEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';

export function EditTurn({ text, onSend, onCancel }: { text: string; onSend: (text: string) => void; onCancel: () => void }) {
  const s = t().chat.turn;
  const [value, setValue] = useState(text);
  const box = useRef<HTMLTextAreaElement>(null);
  useLayoutEffect(() => {
    const el = box.current;
    el?.focus();
    el?.setSelectionRange(el.value.length, el.value.length);
  }, []);
  // As tall as its words, up to half the window.
  useLayoutEffect(() => {
    const el = box.current;
    if (el === null) return;
    el.style.height = 'auto';
    el.style.height = `${el.scrollHeight}px`;
  }, [value]);
  const send = () => {
    if (value.trim() !== '') onSend(value.trim());
  };

  return (
    <div className="w-full rounded-2xl bg-paper p-3 shadow-[inset_0_0_0_1px_var(--stroke-secondary)] focus-within:shadow-[inset_0_0_0_1.5px_var(--accent)]">
      <textarea dir="auto"
        ref={box}
        rows={1}
        aria-label={s.edit}
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => {
          if (e.nativeEvent.isComposing) return;
          if (e.key === 'Escape') {
            e.stopPropagation();
            onCancel();
          }
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            send();
          }
        }}
        className="max-h-[50vh] w-full resize-none bg-transparent px-1 text-text-primary outline-none"
      />
      <div className="mt-2 flex flex-wrap items-center justify-end gap-2">
        <p className="mr-auto px-1 text-xs text-text-tertiary">{s.replaces}</p>
        <Button size="sm" variant="ghost" onClick={onCancel}>
          {s.cancel}
        </Button>
        <Button size="sm" disabled={value.trim() === ''} onClick={send}>
          {s.send}
        </Button>
      </div>
    </div>
  );
}
