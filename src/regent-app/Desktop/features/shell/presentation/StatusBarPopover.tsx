'use client';
// Shared status-bar popover shell: a trigger button plus a small panel that
// opens upward (it anchors off the bottom status bar), dismissed by outside
// click or Esc. Positioning/dismiss/token styling lifted from
// StatusBarModelMenu — the original of this pattern — so every status-bar
// item's popover behaves identically.
import { usePresence } from '@/shared/ui/usePresence';
import { useEffect, useRef, type ReactNode } from 'react';

export interface StatusBarPopoverProps {
  readonly open: boolean;
  readonly onToggle: () => void;
  readonly onClose: () => void;
  /** aria-label for both the trigger button and the panel. */
  readonly label: string;
  readonly triggerContent: ReactNode;
  readonly children: ReactNode;
  readonly align?: 'left' | 'right';
  readonly widthClassName?: string;
}

export function StatusBarPopover({
  open,
  onToggle,
  onClose,
  label,
  triggerContent,
  children,
  align = 'left',
  widthClassName = 'w-56',
}: StatusBarPopoverProps) {
  const rootRef = useRef<HTMLDivElement>(null);
  // Stays up while its exit plays (app/popups.css).
  const { shown, closing } = usePresence(open);

  useEffect(() => {
    if (!open) return;
    const onDocClick = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) onClose();
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.addEventListener('mousedown', onDocClick);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('mousedown', onDocClick);
      document.removeEventListener('keydown', onKeyDown);
    };
  }, [open, onClose]);

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        aria-label={label}
        className="cursor-pointer hover:text-text-primary"
        onClick={onToggle}
      >
        {triggerContent}
      </button>
      {shown && (
        <div
          role="dialog"
          aria-label={label}
          data-closing={closing || undefined}
          className={`pop-spring absolute bottom-full z-10 mb-1.5 ${align === 'left' ? 'left-0 origin-bottom-left' : 'right-0 origin-bottom-right'} ${widthClassName} pop-sheet rounded-2xl px-3.5 py-3 whitespace-normal`}
        >
          {children}
        </div>
      )}
    </div>
  );
}
