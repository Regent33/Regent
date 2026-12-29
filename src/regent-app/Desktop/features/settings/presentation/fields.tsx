'use client';
// The settings input controls that share one chrome recipe: the dirty-tracking
// TextField/NumberField (Apply arms on change), the bare TextInput (commit
// lives elsewhere), and the native SelectField (no picker lib). Re-exported
// from primitives.tsx so call sites keep a single import path.
import { type KeyboardEvent, useId, useState } from 'react';
import { Button } from '@/shared/ui/Button';
import { ChevronDownIcon } from '@/shared/ui/icons';

// Shared control chrome — one border/radius/focus recipe for the text, number,
// and select inputs so every settings field lines up (tokens only).
export const CONTROL =
  'w-full min-w-0 rounded-md bg-well px-2.5 py-1.5 text-[13.5px] text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] outline-none transition-shadow duration-150 placeholder:text-text-tertiary focus:shadow-[inset_0_0_0_1px_var(--accent)]';

/** Free-text field with an Apply button that arms only when the value is
 * dirty vs `value` (the last saved state). Submit on Enter too. `suggestions`
 * become a native datalist: a picker that still takes free text. */
export function TextField({
  value,
  placeholder,
  applyLabel,
  applying,
  onApply,
  label,
  suggestions,
}: {
  value: string;
  placeholder?: string;
  applyLabel: string;
  applying?: boolean;
  onApply: (next: string) => void;
  label: string;
  suggestions?: readonly string[];
}) {
  const [draft, setDraft] = useState(value);
  const listId = useId();
  const dirty = draft !== value && draft.trim() !== '';
  return (
    <form
      className="flex items-center gap-2"
      onSubmit={(e) => {
        e.preventDefault();
        if (dirty) onApply(draft.trim());
      }}
    >
      <input
        aria-label={label}
        className={CONTROL}
        value={draft}
        placeholder={placeholder}
        list={suggestions === undefined ? undefined : listId}
        onChange={(e) => setDraft(e.target.value)}
      />
      {suggestions !== undefined && (
        <datalist id={listId}>
          {suggestions.map((s) => (
            <option key={s} value={s} />
          ))}
        </datalist>
      )}
      <Button size="sm" type="submit" disabled={!dirty || applying === true}>
        {applyLabel}
      </Button>
    </form>
  );
}

/** Bare controlled input (no Apply) — for controls whose commit lives
 * elsewhere (the Model picker's shared Apply, the API-key password field). */
export function TextInput({
  value,
  onChange,
  placeholder,
  label,
  type,
  disabled,
  onKeyDown,
  onBlur,
  replaces,
}: {
  value: string;
  onChange: (next: string) => void;
  placeholder?: string;
  label: string;
  type?: 'text' | 'password';
  /** Clicking into it picks all of it, so what you paste takes its place. */
  replaces?: boolean;
  disabled?: boolean;
  onKeyDown?: (e: KeyboardEvent<HTMLInputElement>) => void;
  onBlur?: () => void;
}) {
  return (
    <input
      aria-label={label}
      type={type ?? 'text'}
      className={CONTROL}
      value={value}
      placeholder={placeholder}
      disabled={disabled === true}
      autoComplete="off"
      onChange={(e) => onChange(e.target.value)}
      onKeyDown={onKeyDown}
      onBlur={onBlur}
      onFocus={replaces === true ? (e) => e.target.select() : undefined}
    />
  );
}

/** Numeric sibling of TextField: an Apply that arms only when the parsed value
 * is a real number AND differs from `value` (the last saved state). Submit on
 * Enter. Guard rendering until the stored value has loaded — like TextField,
 * the draft seeds once from `value` (matches the existing field pattern). */
export function NumberField({
  value,
  placeholder,
  applyLabel,
  applying,
  onApply,
  label,
  min,
  max,
  step,
  canBeEmpty = false,
}: {
  value?: number;
  placeholder?: string;
  applyLabel: string;
  applying?: boolean;
  onApply: (next: number | null) => void;
  label: string;
  min?: number;
  max?: number;
  step?: number;
  /** Emptying the field is an answer too (no limit), saved as null. */
  canBeEmpty?: boolean;
}) {
  // Strip float noise (0.8500000000000001, 0.049999999…) before display/write.
  const initial = value === undefined ? '' : String(Number(value.toPrecision(12)));
  const [draft, setDraft] = useState(initial);
  const parsed = Number(Number(draft).toPrecision(12));
  const empty = draft.trim() === '';
  const dirty = draft !== initial && (empty ? canBeEmpty : !Number.isNaN(parsed));

  // Custom stepper replacing the native spin buttons (which overflow the
  // rounded control chrome) — same step/min/max the native ones honored.
  const bump = (dir: 1 | -1) => {
    const base = draft.trim() === '' || Number.isNaN(parsed) ? (value ?? min ?? 0) : parsed;
    let next = Number((base + dir * (step ?? 1)).toPrecision(12));
    if (min !== undefined && next < min) next = min;
    if (max !== undefined && next > max) next = max;
    setDraft(String(next));
  };
  const STEP_BTN =
    'flex h-3 w-4 items-center justify-center text-text-tertiary hover:text-text-primary';

  return (
    <form
      className="flex items-center gap-2"
      onSubmit={(e) => {
        e.preventDefault();
        if (dirty) onApply(empty ? null : parsed);
      }}
    >
      <span className="relative inline-flex w-full min-w-0 items-center">
        <input
          aria-label={label}
          type="number"
          className={`${CONTROL} pr-6 [appearance:textfield] [&::-webkit-inner-spin-button]:hidden [&::-webkit-outer-spin-button]:hidden`}
          value={draft}
          placeholder={placeholder}
          min={min}
          max={max}
          step={step}
          onChange={(e) => setDraft(e.target.value)}
        />
        <span className="absolute right-1 flex flex-col">
          <button type="button" tabIndex={-1} aria-label={`${label} +`} className={STEP_BTN} onClick={() => bump(1)}>
            <ChevronDownIcon className="size-3 rotate-180" />
          </button>
          <button type="button" tabIndex={-1} aria-label={`${label} −`} className={STEP_BTN} onClick={() => bump(-1)}>
            <ChevronDownIcon className="size-3" />
          </button>
        </span>
      </span>
      <Button size="sm" type="submit" disabled={!dirty || applying === true}>
        {applyLabel}
      </Button>
    </form>
  );
}

/** A real <select>; its list is ours too (app/pickers.css). Writes on change:
 * the caller decides whether that hits config.set or local state. */
export function SelectField({
  value,
  options,
  onChange,
  disabled,
  label,
  placeholder,
}: {
  value: string;
  /** `detail` goes on a line of its own under the label, in the list only. */
  options: readonly { readonly value: string; readonly label: string; readonly detail?: string }[];
  onChange: (next: string) => void;
  disabled?: boolean;
  label: string;
  placeholder?: string;
}) {
  // As a <select> has it: with nothing chosen it is the first one.
  const chosen = options.find((o) => o.value === value)?.label ?? (value === '' ? placeholder : undefined);
  return (
    <span className="pick-box relative inline-flex w-full min-w-0 items-center">
      <select
        aria-label={label}
        className={`${CONTROL} pick h-8.5 cursor-pointer appearance-none pr-8 disabled:cursor-default disabled:opacity-50`}
        value={value}
        disabled={disabled === true}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          // Escape closes the open list, not the page it is on.
          if (e.key === 'Escape' && CSS.supports('selector(:open)') && e.currentTarget.matches(':open')) e.stopPropagation();
        }}
      >
        <button type="button">{chosen ?? options[0]?.label ?? ''}</button>
        {placeholder !== undefined && (
          <option value="" disabled>
            {placeholder}
          </option>
        )}
        {options.map((o) => (
          <option key={o.value} value={o.value} data-detail={o.detail}>
            {o.label}
          </option>
        ))}
      </select>
      <ChevronDownIcon className="pointer-events-none absolute right-2.5 size-3.5 text-text-secondary" />
    </span>
  );
}
