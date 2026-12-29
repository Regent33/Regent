// One of the buttons in a call's bar. On is teal pearl, not only another tint.
import type { ButtonHTMLAttributes } from 'react';

const TONES = {
  plain: 'text-text-secondary hover:bg-hover hover:text-text-primary aria-expanded:bg-sel aria-expanded:text-text-primary',
  on: 'foam',
  /** It is on, and something is wrong with it. */
  bad: 'bg-danger/12 text-danger hover:bg-danger/18',
  end: 'text-danger hover:bg-[#c0342b] hover:text-white',
} as const;

export function CallButton({ tone = 'plain', className = '', ...props }: ButtonHTMLAttributes<HTMLButtonElement> & { tone?: keyof typeof TONES }) {
  return (
    <button
      type="button"
      className={`grid h-10 w-11 cursor-pointer place-items-center rounded-[9px] transition-[color,background-color,scale] duration-150 active:scale-[0.95] disabled:cursor-default disabled:opacity-45 [&>svg]:size-4.75 ${TONES[tone]} ${className}`}
      {...props}
    />
  );
}
