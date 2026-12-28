'use client';
// Typing on a call: the box springs out of the bar, and goes back into it as
// you send, press Escape or press the button again. Regent answers aloud.
import { type FormEvent, type KeyboardEvent, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { paper } from '@/shared/ui/dots/paper';
import { lookUp, watchTyping } from '@/shared/ui/dots/watch';
import { SendIcon } from '@/shared/ui/icons';
import { usePresence } from '@/shared/ui/usePresence';

export function CallTyping({ open, ready, onClose, onSubmit }: {
  open: boolean;
  ready: boolean;
  onClose: () => void;
  onSubmit: (text: string) => void;
}) {
  const s = t().butler;
  const [value, setValue] = useState('');
  const field = useRef<HTMLInputElement>(null);
  const send = useRef<HTMLButtonElement>(null);
  const { shown, closing } = usePresence(open);
  useEffect(() => {
    if (!open) return lookUp();
    field.current?.focus();
  }, [open]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const text = value.trim();
    if (text === '' || !ready) return;
    if (send.current !== null) paper.dots?.pulse(paper.spot(send.current));
    onSubmit(text);
    setValue('');
    onClose();
  };
  // Escape closes this, not the call.
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    onClose();
    document.querySelector<HTMLElement>('[data-type-button]')?.focus();
  };

  if (shown === undefined) return null;
  return (
    <form data-closing={closing || undefined} onSubmit={submit} className="call-typing glass-bar">
      <input
        ref={field}
        value={value}
        maxLength={8_000}
        autoComplete="off"
        aria-label={s.keyboardOpen}
        placeholder={s.keyboardPlaceholder}
        onKeyDown={onKeyDown}
        onFocus={(e) => watchTyping(e.currentTarget)}
        onChange={(e) => {
          setValue(e.target.value);
          watchTyping(e.target);
        }}
        className="min-w-0 flex-1 bg-transparent px-2 text-sm text-text-primary outline-none placeholder:text-text-tertiary"
      />
      <button
        ref={send}
        type="submit"
        aria-label={s.keyboardSend}
        title={s.keyboardSend}
        disabled={!ready || value.trim() === ''}
        className="foam grid size-9 shrink-0 cursor-pointer place-items-center rounded-[9px] active:scale-[0.95] disabled:cursor-default disabled:opacity-45"
      >
        <SendIcon className="size-4.5" />
      </button>
    </form>
  );
}
