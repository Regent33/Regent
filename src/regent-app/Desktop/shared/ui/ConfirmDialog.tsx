'use client';
// Small centered confirm popup — a scrim + compact card, unlike the
// near-fullscreen Overlay (that's for route-replacing surfaces; this is a
// transient yes/no for one destructive action). Esc and a scrim click both
// cancel; the default focus sits on Cancel so Enter never confirms by accident.
// `phrase`: for what can't be brought back, words to type before it goes on.
// In a portal: inside a panel or a message, `fixed` can mean "fixed to that".
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Button } from '@/shared/ui/Button';
import { usePopOrigin } from '@/shared/ui/popOrigin';
import { useModalFocus } from '@/shared/ui/useModalFocus';

export function ConfirmDialog({
  title,
  description,
  confirmLabel,
  cancelLabel,
  phrase,
  safe = false,
  onConfirm,
  onCancel,
}: {
  title: string;
  description?: string;
  confirmLabel: string;
  cancelLabel: string;
  phrase?: { label: string; words: string };
  /** Nothing is lost by a yes: "Connect" was as red as "Remove". */
  safe?: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const cardRef = useRef<HTMLDivElement>(null);
  const [typed, setTyped] = useState('');
  const meant = phrase === undefined || typed.trim().toLocaleLowerCase() === phrase.words.toLocaleLowerCase();
  // Springs out of what asked for it (app/popups.css).
  usePopOrigin(cardRef);
  useModalFocus(cardRef);

  useEffect(() => {
    // Before anyone else hears it: one Esc closed the question and Settings behind it.
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return;
      e.stopPropagation();
      onCancel();
    };
    document.addEventListener('keydown', onKey, true);
    return () => document.removeEventListener('keydown', onKey, true);
  }, [onCancel]);

  const question = (
    <div
      className="pop-scrim fixed inset-0 z-50 flex items-center justify-center bg-scrim p-4"
      role="presentation"
      onClick={(e) => {
        if (e.target === e.currentTarget) onCancel();
      }}
    >
      <div
        ref={cardRef}
        role="alertdialog"
        aria-modal="true"
        aria-label={title}
        className="w-full max-w-sm pop-sheet rounded-2xl p-5 pop-dialog"
      >
        <p className="text-[15px] font-semibold text-text-primary">{title}</p>
        {description !== undefined && <p className="mt-1.5 text-[13px] text-text-secondary">{description}</p>}
        {phrase !== undefined && (
          <label className="mt-4 block text-[13px] text-text-primary">
            {phrase.label}
            <input
              data-autofocus
              autoComplete="off"
              spellCheck={false}
              value={typed}
              onChange={(e) => setTyped(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && meant) onConfirm();
              }}
              className="mt-1.5 h-9 w-full rounded-md bg-well px-3 text-[13.5px] outline-none focus-visible:shadow-[inset_0_0_0_1px_var(--accent)]"
            />
          </label>
        )}
        <div className="mt-4 flex justify-end gap-2">
          <Button data-autofocus={phrase === undefined || undefined} variant="secondary" size="sm" onClick={onCancel}>
            {cancelLabel}
          </Button>
          <Button variant={safe ? undefined : 'danger'} size="sm" disabled={!meant} onClick={onConfirm}>
            {confirmLabel}
          </Button>
        </div>
      </div>
    </div>
  );
  // Drawn to text (the tests), there is no page to lift it onto.
  return typeof document === 'undefined' ? question : createPortal(question, document.body);
}
