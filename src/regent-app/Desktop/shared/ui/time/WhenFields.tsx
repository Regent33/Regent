'use client';
// A time and a day: typed into the field as before, or picked on a clock and a
// month that open beside it. The browser's own pickers can't be styled.
import type { ReactNode } from 'react';
import { t } from '@/shared/i18n/t';
import { CalendarIcon, ClockIcon } from '@/shared/ui/iconsPages';
import { Popover } from '@/shared/ui/Popover';
import { ClockFace } from './ClockFace';
import { readTime, writeTime } from './clock';
import { MonthSheet } from './MonthSheet';

const FIELD =
  'typed-when h-8.5 w-full min-w-0 rounded-md bg-well pr-9 pl-2.5 text-[13.5px] tabular-nums text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] outline-none transition-shadow duration-150 focus:shadow-[inset_0_0_0_1px_var(--accent)]';

function When({ type, label, value, onChange, open, width, icon, children }: {
  type: 'time' | 'date';
  label: string;
  value: string;
  onChange: (value: string) => void;
  /** What the button that opens the picker is called. */
  open: string;
  width: string;
  icon: ReactNode;
  children: (close: () => void) => ReactNode;
}) {
  return (
    <Popover
      label={open}
      align="left"
      width={width}
      gap={6}
      trigger={(props) => (
        <span className="relative flex items-center">
          <input type={type} aria-label={label} className={FIELD} value={value} onChange={(e) => onChange(e.target.value)} />
          <button
            type="button"
            {...props}
            aria-label={open}
            className="absolute right-1 grid size-6.5 cursor-pointer place-items-center rounded text-text-secondary transition-colors hover:bg-hover hover:text-text-primary aria-expanded:bg-hover aria-expanded:text-accent"
          >
            {icon}
          </button>
        </span>
      )}
    >
      {children}
    </Popover>
  );
}

interface FieldProps {
  readonly label: string;
  readonly value: string;
  readonly onChange: (value: string) => void;
}

export function TimeField(props: FieldProps) {
  return (
    <When type="time" {...props} open={t().time.pickTime} width="w-62" icon={<ClockIcon className="size-4" />}>
      {() => <ClockFace time={readTime(props.value) ?? { hour: 9, minute: 0 }} onChange={(time) => props.onChange(writeTime(time))} />}
    </When>
  );
}

export function DateField(props: FieldProps) {
  return (
    <When type="date" {...props} open={t().time.pickDay} width="w-68" icon={<CalendarIcon className="size-4" />}>
      {(close) => (
        <MonthSheet
          value={props.value}
          onPick={(day) => {
            props.onChange(day);
            close();
          }}
        />
      )}
    </When>
  );
}
