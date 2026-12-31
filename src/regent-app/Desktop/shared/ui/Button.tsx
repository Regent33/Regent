// THE button — one primitive, variants own all chrome (Hermes discipline:
// call sites pass variant/size, never className overrides of padding/color).
import type { ButtonHTMLAttributes } from 'react';

type Variant = 'default' | 'jet' | 'secondary' | 'ghost' | 'text' | 'textStrong' | 'danger';
type Size = 'default' | 'sm' | 'icon' | 'iconSm';

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
}

const variants: Record<Variant, string> = {
  // Teal pearl (app/paper.css), deep enough for white words.
  default: 'sea',
  // Somebody else's sign-in: black, as they ask for it.
  jet: 'bg-jet text-on-jet hover:opacity-90',
  // Solid, also under the pointer: on the page the paper's dots would show through.
  secondary:
    'bg-[color-mix(in_srgb,var(--text-primary)_8%,var(--paper))] text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] hover:bg-[color-mix(in_srgb,var(--text-primary)_14%,var(--paper))]',
  ghost: 'bg-transparent text-text-secondary hover:bg-hover hover:text-text-primary',
  text: 'bg-transparent text-text-secondary hover:text-text-primary',
  textStrong: 'bg-transparent font-semibold underline underline-offset-2 text-text-primary',
  // Paper on it, not white: the dark theme's red is a light one.
  danger: 'bg-danger text-paper hover:brightness-110',
};

const sizes: Record<Size, string> = {
  default: 'rounded-md px-3.75 py-2 text-[13px] font-[580]',
  sm: 'rounded-md px-2.75 py-1.5 text-xs font-[550]',
  icon: 'p-2 rounded-md',
  iconSm: 'p-1.5 rounded-sm',
};

/** Drop the size's own `rounded-*` when the caller supplies one.
 *
 * Two Tailwind rounding utilities on one element do not resolve by class order —
 * the stylesheet decides, and the caller loses. The composer's send button asked
 * for `rounded-full` and rendered square for exactly this reason. Rounding is
 * the only property a size sets that callers override, so this stays a rule
 * about rounding rather than a general class-merge dependency. */
function sizeClasses(size: Size, className: string): string {
  if (!/(^|\s)rounded-/.test(className)) return sizes[size];
  return sizes[size]
    .split(' ')
    .filter((c) => !c.startsWith('rounded-'))
    .join(' ');
}

export function Button({
  variant = 'default',
  size = 'default',
  className = '',
  type = 'button',
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={`inline-flex cursor-pointer select-none items-center justify-center gap-1.5 whitespace-nowrap transition-[color,background-color,opacity,scale] duration-150 active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${sizeClasses(size, className)} ${className}`}
      {...props}
    />
  );
}
