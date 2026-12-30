// The only search input: a well in its surface, with a teal line while you type.
import type { InputHTMLAttributes } from 'react';
import { SearchIcon } from '@/shared/ui/icons';

export interface SearchFieldProps extends InputHTMLAttributes<HTMLInputElement> {
  label: string;
}

export function SearchField({ label, className = '', ...props }: SearchFieldProps) {
  return (
    <div
      className={`flex h-9 items-center gap-2.5 rounded-md bg-well px-3 text-text-tertiary transition-shadow duration-150 focus-within:text-text-secondary focus-within:shadow-[inset_0_0_0_1px_var(--accent)] ${className}`}
    >
      <SearchIcon className="size-4 shrink-0" />
      <input
        type="search"
        aria-label={label}
        className="w-full bg-transparent text-[13.5px] text-text-primary outline-none placeholder:text-text-tertiary focus-visible:outline-none"
        {...props}
      />
    </div>
  );
}
