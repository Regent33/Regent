'use client';
// A month to pick a day from. Days that are over can't be picked.
import { useState } from 'react';
import { language, t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ChevronRightIcon } from '@/shared/ui/iconsShell';
import { firstDay, readDay, weeksOf, writeDay } from './clock';

const STEP = 'grid size-8 cursor-pointer place-items-center rounded-lg text-text-secondary transition-colors hover:bg-hover hover:text-text-primary disabled:cursor-default disabled:opacity-35 disabled:hover:bg-transparent';

export function MonthSheet({ value, onPick }: { value: string; onPick: (day: string) => void }) {
  const s = t().time;
  const today = writeDay(new Date());
  const start = readDay(value) ?? new Date();
  const [month, setMonth] = useState({ year: start.getFullYear(), month: start.getMonth() });
  const weeks = weeksOf(month.year, month.month, firstDay(navigator.language));
  const go = (by: number) => {
    const to = new Date(month.year, month.month + by, 1);
    setMonth({ year: to.getFullYear(), month: to.getMonth() });
  };
  const name = new Date(month.year, month.month, 1).toLocaleDateString(language(), { month: 'long', year: 'numeric' });
  const letters = new Intl.DateTimeFormat(language(), { weekday: 'narrow' });
  const over = writeDay(new Date(month.year, month.month, 1)) <= today;
  return (
    <div className="p-3 select-none">
      <div className="flex items-center gap-1 pb-1.5 pl-2">
        <p aria-live="polite" className="flex-1 text-sm font-semibold text-text-primary first-letter:uppercase">{name}</p>
        <button type="button" className={STEP} aria-label={s.earlier} disabled={over} onClick={() => go(-1)}>
          <ChevronRightIcon className="size-4 rotate-180" />
        </button>
        <button type="button" className={STEP} aria-label={s.later} onClick={() => go(1)}>
          <ChevronRightIcon className="size-4" />
        </button>
      </div>
      <div className="grid grid-cols-7 justify-items-center">
        {weeks[0]!.map((day) => (
          <span key={day.getDay()} aria-hidden className="grid h-7 place-items-center text-xs text-text-tertiary">{letters.format(day)}</span>
        ))}
        {weeks.flat().map((day) => {
          const id = writeDay(day);
          if (day.getMonth() !== month.month) return <span key={id} />;
          const [on, now] = [id === value, id === today];
          return (
            <button
              key={id}
              type="button"
              disabled={id < today}
              aria-pressed={on}
              aria-label={day.toLocaleDateString(language(), { dateStyle: 'full' })}
              onClick={() => onPick(id)}
              className={`grid size-8.5 cursor-pointer place-items-center rounded-full text-[13.5px] tabular-nums transition-colors duration-150 disabled:cursor-default disabled:text-text-tertiary disabled:opacity-55 ${
                on ? 'bg-accent-fill font-semibold text-on-accent' : `text-text-primary enabled:hover:bg-hover ${now ? 'font-semibold shadow-[inset_0_0_0_1.5px_var(--stroke-secondary)]' : ''}`
              }`}
            >
              {day.getDate()}
            </button>
          );
        })}
      </div>
      {value !== today && (
        <div className="flex justify-end pt-1.5">
          <Button size="sm" variant="ghost" onClick={() => onPick(today)}>{s.today}</Button>
        </div>
      )}
    </div>
  );
}
