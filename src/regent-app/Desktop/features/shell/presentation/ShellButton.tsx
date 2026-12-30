'use client';
// The shell's small square buttons: one sign, a name for screen readers and a tooltip.
import type { ButtonHTMLAttributes, ReactNode } from 'react';

export function ShellButton({
  label,
  hint = label,
  children,
  className = '',
  ...props
}: Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'title'> & { label: string; hint?: string; children: ReactNode }) {
  return (
    <button
      type="button"
      aria-label={label}
      title={hint}
      className={`grid size-7.5 shrink-0 cursor-pointer place-items-center rounded-md text-text-secondary transition-[scale,background-color] duration-150 hover:bg-hover hover:text-text-primary active:scale-93 ${className}`}
      {...props}
    >
      {children}
    </button>
  );
}
