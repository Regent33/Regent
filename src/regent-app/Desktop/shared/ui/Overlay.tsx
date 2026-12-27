'use client';
// A big pop-up over the App: one sheet of glass in the middle, with the page's
// own paper inside. It springs out of whatever opened it and shrinks back into
// it as it closes (`pop-dialog`, app/popups.css; shared/ui/popOrigin). A press
// beside it closes it; Esc is handled by the overlays store. In a portal, or a
// page's soft edge (`soft-ends`, app/popups.css) would fade the pop-up too.
import { type ReactNode, useRef } from 'react';
import { createPortal } from 'react-dom';
import { usePopOrigin } from '@/shared/ui/popOrigin';
import { useModalFocus } from '@/shared/ui/useModalFocus';
import { CloseIcon } from '@/shared/ui/icons';

/** The sheet's paper: what you read stands on it, a menu beside it on the glass. */
export function Pane({ className = 'm-2', children }: { className?: string; children: ReactNode }) {
  return (
    <div
      className={`min-h-0 min-w-0 overflow-hidden rounded-[10px] bg-paper shadow-[0_0_0_1px_var(--stroke-tertiary)] ${className}`}
    >
      {children}
    </div>
  );
}

export function Overlay({
  label,
  closeLabel,
  onClose,
  closing = false,
  small = false,
  wide = false,
  children,
}: {
  label: string;
  closeLabel: string;
  onClose: () => void;
  /** On its way out (shared/ui/usePresence): it shrinks back. */
  closing?: boolean;
  /** As tall as what is in it, for one thing and not a whole page. */
  small?: boolean;
  /** Takes the room there is, for something to read. */
  wide?: boolean;
  children: ReactNode;
}) {
  const card = useRef<HTMLDivElement>(null);
  usePopOrigin(card);
  useModalFocus(card);
  return createPortal(
    <div
      data-closing={closing || undefined}
      className="pop-scrim fixed inset-0 z-50 grid place-items-center bg-scrim p-5 text-[13.5px] text-text-primary"
      role="presentation"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={card}
        data-closing={closing || undefined}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        className={`pop-dialog pop-sheet relative grid outline-none! w-full grid-rows-[minmax(0,1fr)] overflow-hidden rounded-2xl ${
          wide ? 'h-full max-h-250 max-w-325' : `max-h-[min(664px,100%)] ${small ? 'max-w-150' : 'h-full max-w-225'}`
        }`}
      >
        <button
          type="button"
          aria-label={closeLabel}
          title={closeLabel}
          className="absolute top-5 right-5 z-10 cursor-pointer rounded-md p-1.5 text-text-secondary hover:bg-hover hover:text-text-primary"
          onClick={onClose}
        >
          <CloseIcon className="size-4" />
        </button>
        {children}
      </div>
    </div>,
    document.body,
  );
}
