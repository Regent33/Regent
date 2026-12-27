'use client';
// When a job runs: how often, and beside it only what that needs. Below, the
// same in plain words with the next time, or what is still missing.
import { t } from '@/shared/i18n/t';
import { CONTROL, SelectField } from '@/features/settings/presentation/primitives';
import { type Kind, KINDS } from '@/features/cron/domain/plan';
import { WEEK, weekday } from '@/features/cron/domain/words';
import type { JobFormState } from '@/features/cron/viewmodels/useJobForm';

const DAY =
  'grid h-8 min-w-11 cursor-pointer place-items-center rounded-md px-2 text-[13px] font-[530] text-text-secondary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] transition-[color,background-color,scale] duration-150 select-none hover:bg-hover hover:text-text-primary active:scale-[0.97] peer-checked:bg-text-primary peer-checked:text-paper peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent';

function Days({ days, onChange }: { days: readonly number[]; onChange: (days: readonly number[]) => void }) {
  return (
    <div role="group" aria-label={t().cron.form.days} className="mt-2.5 flex flex-wrap gap-1.5">
      {WEEK.map((day) => (
        <label key={day}>
          <input
            type="checkbox"
            className="peer sr-only"
            aria-label={weekday(day, 'long')}
            checked={days.includes(day)}
            onChange={(e) => onChange(e.target.checked ? [...days, day] : days.filter((one) => one !== day))}
          />
          <span aria-hidden className={DAY}>
            {weekday(day)}
          </span>
        </label>
      ))}
    </div>
  );
}

export function WhenField({ form }: { form: JobFormState }) {
  const s = t().cron.form;
  const { plan, pick, says, lacks } = form;
  const timed = plan.kind !== 'every' && plan.kind !== 'custom';
  return (
    <fieldset>
      <legend className="text-sm font-medium text-text-primary">{s.when}</legend>
      <div className="mt-1 flex flex-wrap gap-2">
        <span className="w-58 max-w-full">
          <SelectField label={s.when} value={plan.kind} options={KINDS.map((kind) => ({ value: kind, label: s.kinds[kind] }))} onChange={(kind) => pick({ kind: kind as Kind })} />
        </span>
        {plan.kind === 'once' && (
          <span className="w-38">
            <input type="date" aria-label={s.date} className={CONTROL} value={plan.date} onChange={(e) => pick({ date: e.target.value })} />
          </span>
        )}
        {timed && (
          <span className="w-32">
            <input type="time" aria-label={s.time} className={CONTROL} value={plan.time} onChange={(e) => pick({ time: e.target.value })} />
          </span>
        )}
        {plan.kind === 'every' && (
          <>
            <span className="w-20">
              <input type="number" min={1} step={1} aria-label={s.every} className={CONTROL} value={plan.count} onChange={(e) => pick({ count: e.target.value })} />
            </span>
            <span className="w-32">
              <SelectField label={s.unit} value={plan.unit} options={[{ value: 'm', label: s.minutes }, { value: 'h', label: s.hours }]} onChange={(unit) => pick({ unit: unit as 'm' | 'h' })} />
            </span>
          </>
        )}
        {plan.kind === 'custom' && (
          <span className="min-w-40 flex-1">
            <input
              aria-label={s.line}
              aria-describedby="cron-line-hint"
              className={`${CONTROL} font-mono`}
              maxLength={100}
              spellCheck={false}
              autoComplete="off"
              placeholder="0 9 1 * *"
              value={plan.line}
              onChange={(e) => pick({ line: e.target.value })}
            />
          </span>
        )}
      </div>
      {plan.kind === 'days' && <Days days={plan.days} onChange={(days) => pick({ days })} />}
      {plan.kind === 'custom' && (
        <p id="cron-line-hint" className="mt-1.5 text-xs text-pretty [word-spacing:0.15em] text-text-secondary">
          {s.lineHint}
        </p>
      )}
      <p role="status" className={`mt-2.5 text-[13.5px] text-pretty ${says !== undefined ? 'text-text-primary' : lacks?.quiet === true ? 'text-text-secondary' : 'text-danger'}`}>
        {says ?? lacks?.text}
      </p>
    </fieldset>
  );
}
