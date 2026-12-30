'use client';
// A heading that folds away what is under it. It stays as it was left until
// Regent is closed: Settings opens at the same place again and again.
import { type ReactNode, useId, useState } from 'react';
import { ChevronDownIcon } from '@/shared/ui/icons';

const left = new Map<string, boolean>();

export function Fold({ title, hint, count, defaultOpen, children }: {
  title: string;
  /** A fold inside a section: it looks like the rows beside it (FieldRow), with
   * this under its name, and what it holds is set in. */
  hint?: string;
  /** How many things are in it. */
  count?: number;
  defaultOpen: boolean;
  children: ReactNode;
}) {
  const [open, setOpen] = useState(left.get(title) ?? defaultOpen);
  // `aria-expanded` alone says that something opened, and not what.
  const bodyId = useId();
  const press = {
    type: 'button',
    'aria-expanded': open,
    'aria-controls': bodyId,
    onClick: () => {
      left.set(title, !open);
      setOpen(!open);
    },
  } as const;
  if (hint !== undefined) {
    return (
      <>
        <button {...press} className="group flex w-full items-center gap-5 py-3 text-left">
          <span className="min-w-0 flex-1">
            <span className="block text-sm font-[580] text-text-primary">{title}</span>
            <span className="mt-0.5 block text-[13px] text-text-secondary">{hint}</span>
          </span>
          <ChevronDownIcon className={`mr-2.5 size-4 shrink-0 text-text-tertiary transition-transform group-hover:text-text-primary ${open ? 'rotate-180' : ''}`} />
        </button>
        {open && <div id={bodyId} className="mb-2 ml-0.5 border-l border-stroke-secondary pl-4">{children}</div>}
      </>
    );
  }
  return (
    <div className="mt-4 first:mt-0">
      <button
        {...press}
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
