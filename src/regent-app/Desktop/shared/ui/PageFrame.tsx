'use client';
// A page on the dotted paper: its name, one line about it, a button if there is
// something to start, and what the page holds.
import type { ReactNode } from 'react';
import { usePaper } from '@/shared/ui/dots/paper';

export function PageFrame({ title, about, action, wide = false, children }: {
  title: string;
  about: string;
  action?: ReactNode;
  /** For what needs the width, such as a board of columns. */
  wide?: boolean;
  children: ReactNode;
}) {
  usePaper('paper');
  return (
    <div className={`page mx-auto w-full ${wide ? 'max-w-360' : 'max-w-265'} px-11 pb-12.5 max-[1180px]:px-7.5`}>
      <header className="pt-11 pb-6.5">
        <h1 className="on-paper w-max max-w-full text-[35px] leading-[1.15] font-[640] tracking-[-0.028em] text-text-primary">
          {title}
        </h1>
        <p className="on-paper mt-2 w-max max-w-full text-[15px] text-text-secondary">{about}</p>
        {action !== undefined && <div className="mt-4.5 flex flex-wrap gap-2">{action}</div>}
      </header>
      {children}
    </div>
  );
}

/** The name of a part of the page, with a line about it if it needs one. */
export function PageHead({ title, about }: { title: string; about?: string }) {
  return (
    <div className="mt-9 mb-3">
      <h2 className="on-paper w-max max-w-full text-[17px] font-[620] tracking-[-0.012em] text-text-primary">{title}</h2>
      {about !== undefined && <p className="on-paper mt-0.5 max-w-prose text-[13px] text-text-secondary">{about}</p>}
    </div>
  );
}

/** Stands where something will be, in its size, while it is on its way. */
export function Skeleton({ className }: { className: string }) {
  return <div aria-hidden className={`rounded-lg bg-hover motion-safe:animate-pulse ${className}`} />;
}
