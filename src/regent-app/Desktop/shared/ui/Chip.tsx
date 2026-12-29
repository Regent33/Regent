// One of a row of filters. The chosen one is black: it is what you picked.
import type { ReactNode } from 'react';

export function Chip({ on, onClick, children }: { on: boolean; onClick: () => void; children: ReactNode }) {
  return (
    <button
      type="button"
      aria-pressed={on}
      onClick={onClick}
      className={`flex h-8 cursor-pointer items-center gap-1.75 whitespace-nowrap rounded-md px-3 text-[13px] font-[530] transition-colors duration-100 ${
        on ? 'bg-jet text-on-jet' : 'text-text-secondary hover:bg-hover hover:text-text-primary'
      }`}
    >
      {children}
    </button>
  );
}
