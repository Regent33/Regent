'use client';
// A diagram on a sheet of its own, over the whole window. Esc or the button
// closes it. In a portal: a message keeps everything in it to itself, and the
// chat fades out at its edges.
import { type ReactNode, useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { t } from '@/shared/i18n/t';
import { CloseIcon } from '@/shared/ui/icons';
import { DiagramStage } from '@/shared/ui/markdown/DiagramStage';
import { useModalFocus } from '@/shared/ui/useModalFocus';

export function DiagramLightbox({ title, solid, onClose, children }: {
  title: string;
  solid?: boolean;
  onClose: () => void;
  children: (zoom: number) => ReactNode;
}) {
  const s = t().chat.markdown;
  const sheet = useRef<HTMLDivElement>(null);
  useModalFocus(sheet);
  useEffect(() => {
    // Before anyone else hears it: Esc also leaves Butler.
    const onEscape = (event: KeyboardEvent) => {
      const { key: name } = event;
      if (name !== 'Escape') return;
      event.stopPropagation();
      onClose();
    };
    document.addEventListener('keydown', onEscape, true);
    return () => document.removeEventListener('keydown', onEscape, true);
  }, [onClose]);
  return createPortal(
    <div ref={sheet} role="dialog" aria-modal="true" aria-label={title || s.openDiagram} className="fixed inset-0 z-50 bg-paper pop-scrim outline-none!">
      <DiagramStage about={title} solid={solid} className="top-20 bottom-8">{children}</DiagramStage>
      <h2 className="pointer-events-none absolute inset-x-24 top-9 text-center text-[22px] font-[640] tracking-[-0.015em] text-balance text-text-primary">{title}</h2>
      <button
        type="button"
        data-autofocus
        aria-label={s.closeDiagram}
        title={s.closeDiagram}
        onClick={onClose}
        className="absolute top-4 right-5 grid size-9 cursor-pointer place-items-center rounded-lg text-text-secondary transition-colors hover:bg-hover hover:text-text-primary active:scale-[0.95]"
      >
        <CloseIcon className="size-5" />
      </button>
    </div>,
    document.body,
  );
}
