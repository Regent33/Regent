'use client';
// The one way into the Library: a path, a web address or a chosen file, then
// its price, then a yes. `open` shows the field at once, on an empty Library.
import { useId, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { PlusIcon } from '@/shared/ui/icons';
import type { AddSource as Add } from '@/features/graph/viewmodels/useAddSource';

export function AddSource({ add, open = false }: { add: Add; open?: boolean }) {
  const s = t().graph.library.add;
  const [shown, setShown] = useState(open);
  const { step } = add;
  if (!shown && step.at === 'ask' && step.error === undefined)
    return (
      <div className="px-2 pb-2">
        <Button variant="ghost" size="sm" className="w-full justify-start rounded-sm" onClick={() => setShown(true)}>
          <PlusIcon className="size-3.5" /> {s.open}
        </Button>
        {step.note !== undefined && <p role="status" className="px-3 pt-1 text-xs text-text-tertiary">{step.note}</p>}
      </div>
    );
  return (
    <section aria-label={s.title} className="space-y-3 px-4 pb-4 pt-1 text-left text-xs text-text-secondary">
      {step.at === 'ask' && <AskForm add={add} error={step.error} note={step.note} onClose={open ? undefined : () => setShown(false)} />}
      {(step.at === 'checking' || step.at === 'adding') && (
        <p role="status" className="flex items-center gap-2 py-1">
          <Loader />
          <span className="min-w-0 break-words">{step.at === 'checking' ? s.checking(step.name) : s.adding(step.name)}</span>
        </p>
      )}
      {step.at === 'checking' && <Button variant="ghost" size="sm" onClick={add.cancel}>{s.cancel}</Button>}
      {step.at === 'offer' && (
        <>
          <div role="status" className="space-y-1">
            <p className="break-words text-sm font-medium text-text-primary">{s.price(step.price.name, step.price.bytes)}</p>
            <p className="break-words leading-relaxed">{s.cost(step.price.model, step.price.reads, step.price.writes)}</p>
          </div>
          <div className="flex gap-2">
            <Button size="sm" autoFocus onClick={() => (setShown(open), add.confirm())}>{s.yes}</Button>
            <Button variant="ghost" size="sm" onClick={add.cancel}>{s.cancel}</Button>
          </div>
        </>
      )}
    </section>
  );
}

function AskForm({ add, error, note, onClose }: { add: Add; error?: string; note?: string; onClose?: () => void }) {
  const s = t().graph.library.add;
  const id = useId();
  const [from, setFrom] = useState('');
  return (
    <form
      className="space-y-2.5"
      onSubmit={(e) => {
        e.preventDefault();
        add.check(from);
      }}
    >
      <label htmlFor={id} className="block font-medium text-text-primary">{s.label}</label>
      <input
        id={id}
        autoFocus
        value={from}
        placeholder={s.placeholder}
        spellCheck={false}
        onChange={(e) => setFrom(e.target.value)}
        className="h-9 w-full rounded-md bg-well px-3 text-[13.5px] text-text-primary shadow-[inset_0_0_0_1px_var(--stroke-secondary)] outline-none transition-shadow duration-150 placeholder:text-text-tertiary focus:shadow-[inset_0_0_0_1px_var(--accent)]"
      />
      <div className="flex flex-wrap items-center gap-2">
        <Button size="sm" type="submit" disabled={from.trim() === ''}>{s.next}</Button>
        <Button variant="secondary" size="sm" onClick={add.choose}>{s.choose}</Button>
        {onClose !== undefined && (
          <Button variant="ghost" size="sm" onClick={() => (add.cancel(), onClose())}>{s.cancel}</Button>
        )}
      </div>
      {error !== undefined && <ErrorState compact description={error} />}
      {note !== undefined && <p role="status">{note}</p>}
      <p className="text-text-tertiary">{s.drop}</p>
    </form>
  );
}
