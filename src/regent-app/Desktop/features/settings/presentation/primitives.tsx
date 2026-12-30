'use client';
// Settings field kit (Hermes primitives.tsx equivalent): a Section wrapper and
// the label-left/control-right FieldRow grid (control vertically centered — the
// "centered Apply"). The input controls (TextField/TextInput/NumberField/
// SelectField) live in fields.tsx and are re-exported here so every section
// keeps one import path.
import { type ReactNode } from 'react';

export { CONTROL, NumberField, SelectField, TextField, TextInput } from '@/features/settings/presentation/fields';

export function Section({
  title,
  description,
  children,
}: {
  title: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <div className="px-7 pt-5.5 pb-8">
      <h2 className="pr-10 text-2xl font-[640] tracking-[-0.022em] text-text-primary">{title}</h2>
      {description !== undefined && <p className="mt-1 max-w-[60ch] text-[13px] text-text-secondary">{description}</p>}
      <div className="mt-4">{children}</div>
    </div>
  );
}

export function FieldRow({
  label,
  description,
  control,
  fit = false,
}: {
  label: string;
  description?: ReactNode;
  control: ReactNode;
  /** The control is as wide as it needs, not a column of its own. */
  fit?: boolean;
}) {
  return (
    <div
      className={`grid gap-x-5 gap-y-3 py-3 sm:items-center ${
        fit ? 'sm:grid-cols-[minmax(8rem,1fr)_minmax(0,auto)]' : 'sm:grid-cols-[minmax(0,1fr)_minmax(11rem,16rem)]'
      }`}
    >
      <div className="min-w-0">
        <p className="text-sm font-[580] text-text-primary">{label}</p>
        {description !== undefined && <p className="mt-0.5 text-[13px] text-text-secondary">{description}</p>}
      </div>
      <div className="row-end max-w-full min-w-0 sm:justify-self-end [&>.pick-box]:min-w-46">{control}</div>
    </div>
  );
}

/** A label above its control, with a hint beside it. */
export function Labeled({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <label className="block">
      <span className="text-sm font-medium text-text-primary">{label}</span>
      {hint !== undefined && <span className="ml-2 text-xs text-text-tertiary">{hint}</span>}
      <div className="mt-1">{children}</div>
    </label>
  );
}
