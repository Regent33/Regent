// An inline notice that something is wrong. It sits where it is put and takes
// no room from what is around it when the caller positions it absolutely.
import type { ReactNode } from 'react';
import { ErrorIcon } from '@/shared/ui/icons';

export function Banner({ id, className = '', children }: { id?: string; className?: string; children: ReactNode }) {
  return (
    <div
      id={id}
      role="alert"
      className={`flex items-start gap-2.5 rounded-lg bg-surface-raised shadow-[inset_0_0_0_1px_color-mix(in_srgb,var(--danger)_40%,transparent)] px-3 py-2.5 text-sm text-text-primary ${className}`}
    >
      <ErrorIcon className="mt-0.5 size-4 shrink-0 text-danger" />
      <p className="min-w-0 text-balance wrap-break-word">{children}</p>
    </div>
  );
}
