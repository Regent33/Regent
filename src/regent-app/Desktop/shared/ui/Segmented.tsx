'use client';
// A row of exclusive choices: a styled native radio group, so arrow keys, focus
// and the accessible name come from the browser (like Switch, which does the
// same with a checkbox). The highlight glides to the one you pick (PillGlide).
// `describedBy` points one choice at a line that explains it.
import { type ReactNode, useId } from 'react';
import { PillGlide } from '@/shared/ui/PillGlide';

export interface SegmentedOption<T extends string> {
  readonly id: T;
  readonly label: string;
  readonly icon?: ReactNode;
  /** How many there are, after the label. */
  readonly count?: number;
  /** Shown as the tooltip. */
  readonly title?: string;
  /** The id of an element that describes this choice. */
  readonly describedBy?: string;
}

/** `chips`: no well, and the picked one black, as the filters of a page are. */
type Look = 'well' | 'chips';

const PILL: Record<Look, string> = { well: 'rounded-[7px] py-1', chips: 'h-8 rounded-md' };

function Pill<T extends string>({ option, look, className = '' }: { option: SegmentedOption<T>; look: Look; className?: string }) {
  return (
    <span
      className={`flex shrink-0 items-center gap-1.75 whitespace-nowrap px-3 text-[13px] font-[530] ${PILL[look]} ${className}`}
    >
      {option.icon}
      <span>{option.label}</span>
      {option.count !== undefined && <span className="-ml-0.75 font-normal tabular-nums opacity-70">{option.count}</span>}
    </span>
  );
}

export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
  look = 'well',
  wraps = false,
  className = '',
}: {
  label: string;
  options: readonly SegmentedOption<T>[];
  value: T | undefined;
  onChange: (id: T) => void;
  look?: Look;
  /** A long row goes on in the next line; it scrolls sideways otherwise. */
  wraps?: boolean;
  className?: string;
}) {
  const name = useId();
  const chips = look === 'chips';
  const row = `${chips ? 'gap-1 p-0.5' : 'gap-0.5 p-0.75'}`;
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className={`relative inline-flex max-w-full ${wraps ? 'flex-wrap' : 'overflow-x-auto [scrollbar-width:none]'} ${row} ${
        chips ? '' : 'rounded-md bg-well'
      } ${className}`}
    >
      {/* In a well the picked one is a raised thumb, as a native segmented
          control draws it; a hover-grey fill barely showed (1.2:1). */}
      {!chips && (
        <PillGlide on={value} className="rounded-[7px] bg-(--thumb) shadow-(--shadow-thumb) ring-1 ring-stroke-tertiary" />
      )}
      {options.map((option) => (
        <label key={option.id} title={option.title} className="shrink-0">
          <input
            type="radio"
            name={name}
            className="peer sr-only"
            checked={option.id === value}
            aria-describedby={option.describedBy}
            onChange={() => onChange(option.id)}
          />
          <Pill
            option={option}
            look={look}
            className={`relative cursor-pointer select-none text-text-secondary transition-[color,background-color,scale] duration-150 peer-checked:text-text-primary peer-focus-visible:outline-2 peer-focus-visible:outline-offset-1 peer-focus-visible:outline-accent peer-disabled:cursor-not-allowed peer-disabled:opacity-50 ${
              chips
                ? '[:not(:checked)~&]:hover:bg-hover [:not(:checked)~&]:hover:text-text-primary'
                : 'hover:text-text-primary active:scale-[0.97]'
            }`}
          />
        </label>
      ))}
      {chips && (
        <PillGlide on={value} className={`flex bg-jet text-on-jet ${row} ${wraps ? 'w-full flex-wrap' : 'w-max min-w-full'}`}>
          {options.map((option) => (
            <Pill key={option.id} option={option} look={look} />
          ))}
        </PillGlide>
      )}
    </div>
  );
}
