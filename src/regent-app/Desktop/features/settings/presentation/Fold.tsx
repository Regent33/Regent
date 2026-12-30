'use client';
// A heading that folds away what is under it. It stays as it was left until
// Regent is closed: Settings opens at the same place again and again.
import { type ReactNode, useId, useState } from 'react';
import { ChevronDownIcon } from '@/shared/ui/icons';

const left = new Map<string, boolean>();

export function Fold({ title, count, defaultOpen, children }: {
  title: string;
  /** How many things are in it. */
  count?: number;
  defaultOpen: boolean;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(left.get(title) ?? defaultOpen);
  // `aria-expanded` alone says that something opened, and not what.
  const bodyId = useId();
  return (
    <div className="mt-4 first:mt-0">
      <button
        type="button"
        aria-expanded={open}
        aria-controls={bodyId}
        onClick={() => {
          left.set(title, !open);
          setOpen(!open);
        }}
        className="flex w-full items-center gap-2 py-1 text-left text-sm font-semibold text-text-primary"
      >
        <ChevronDownIcon className={`size-3.5 text-text-tertiary transition-transform ${open ? '' : '-rotate-90'}`} />
        {title}
        {count !== undefined && <span className="text-xs font-normal text-text-tertiary">{count}</span>}
      </button>
      {open && <div id={bodyId} className="mt-1">{children}</div>}
    </div>
  );
}
