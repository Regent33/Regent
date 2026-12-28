// Flat label/description/trailing row for rails, lists, and settings.
// No per-row borders — grouping comes from spacing (flat-not-boxed).
import type { ButtonHTMLAttributes, ReactNode } from 'react';

export interface ListRowProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  icon?: ReactNode;
  label: string;
  description?: string;
  trailing?: ReactNode;
  active?: boolean;
  /** Tighter row for long lists (session rail). */
  dense?: boolean;
}

export function ListRow({
  icon,
  label,
  description,
  trailing,
  active = false,
  dense = false,
  className = '',
  ...props
}: ListRowProps) {
  return (
    <button
      type="button"
      aria-current={active ? true : undefined}
      className={`flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 text-left transition-colors duration-100 ${
        dense ? 'py-1' : 'py-1.5'
      } ${
        active ? 'bg-sel font-[550] text-text-primary shadow-[inset_0_1px_0_var(--edge)]' : 'text-text-secondary hover:bg-hover hover:text-text-primary'
      } ${className}`}
      {...props}
    >
      {icon !== undefined && <span className="shrink-0 text-text-tertiary">{icon}</span>}
      <span className="min-w-0 flex-1">
        <span className={`block truncate ${dense ? 'text-[13px]' : 'text-[13.5px]'}`}>
          {label}
        </span>
        {description !== undefined && (
          <span className={`block truncate text-text-tertiary ${dense ? 'text-[11px]' : 'text-xs'}`}>
            {description}
          </span>
        )}
      </span>
      {trailing !== undefined && <span className="shrink-0 text-xs text-text-tertiary">{trailing}</span>}
    </button>
  );
}
