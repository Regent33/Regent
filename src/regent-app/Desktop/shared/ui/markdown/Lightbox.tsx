'use client';
// One picture, full screen, closed by a click or Esc. In a portal: inside a
// moved or scaled card, `fixed` means "fixed to that card".
import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { t } from '@/shared/i18n/t';
import { useModalFocus } from '@/shared/ui/useModalFocus';

export function Lightbox({ src, alt, onClose }: { src: string; alt?: string; onClose: () => void }) {
  const view = useRef<HTMLDivElement>(null);
  useModalFocus(view);
  useEffect(() => {
    // Before anyone else hears it: Esc also leaves Butler, and one press
    // closed the picture and the call with it.
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      onClose();
    };
    document.addEventListener('keydown', onKey, true);
    return () => document.removeEventListener('keydown', onKey, true);
  }, [onClose]);

  return createPortal(
    <div
      ref={view}
      role="presentation"
      className="fixed inset-0 z-50 flex items-center justify-center bg-scrim p-6 pop-scrim outline-none!"
      onClick={onClose}
    >
      <button type="button" aria-label={t().chat.markdown.closeImage} data-autofocus className="cursor-zoom-out outline-none!">
        <img
          src={src}
          alt={alt ?? ''}
          className="max-h-[90vh] max-w-[90vw] rounded-md object-contain"
          style={{ boxShadow: 'var(--shadow-elev)' }}
        />
      </button>
    </div>,
    document.body,
  );
}
