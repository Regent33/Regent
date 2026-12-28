'use client';
// "?" overlay: a static reference list of the shell's keyboard shortcuts.
// Shell-local state (see Shell.tsx), not the overlays store — it can float
// above whatever else is on screen without needing a new OverlayId. Scrim +
// click-away close it, mirroring CommandPalette's chrome; Esc is handled by
// the same keydown listener that opens it (Shell.tsx).
import { useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { usePopOrigin } from '@/shared/ui/popOrigin';
import { useModalFocus } from '@/shared/ui/useModalFocus';
import { KEYBINDS } from '@/shared/state/keybinds';

export function KeybindPanel({ onClose }: { onClose: () => void }) {
  const s = t().shell.keybinds;
  const card = useRef<HTMLDivElement>(null);
  usePopOrigin(card);
  useModalFocus(card);

  return (
    <div className="fixed inset-0 z-[60]">
      <div className="pop-scrim absolute inset-0 bg-scrim" onClick={onClose} aria-hidden />
      <div
        ref={card}
        role="dialog"
        aria-modal="true"
        aria-label={s.label}
        className="relative mx-auto mt-[14vh] w-[400px] max-w-[90vw] pop-sheet rounded-2xl p-5 pop-dialog outline-none!"
      >
        <p className="mb-3 text-[17px] font-[640] tracking-[-0.012em] text-text-primary">{s.title}</p>
        <ul className="flex flex-col gap-2">
          {KEYBINDS.map((bind) => (
            <li key={bind.action} className="flex items-center justify-between gap-4 text-[13.5px]">
              <span className="text-text-secondary">{s.actions[bind.action]}</span>
              <kbd className="shrink-0 rounded-[5px] border border-stroke-secondary px-1.5 py-px font-body text-[11px] font-medium text-text-secondary">
                {bind.combo}
              </kbd>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
