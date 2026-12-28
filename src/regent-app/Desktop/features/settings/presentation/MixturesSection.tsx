'use client';
// Several models on one question: who answers, who writes the final answer.
// The terminal has the same as `regent mom`.
import { useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { modelName } from '@/shared/ui/displayModel';
import { CloseIcon, PlusIcon } from '@/shared/ui/icons';
import { SelectField, TextInput } from '@/features/settings/presentation/primitives';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import type { NamedModel } from '@/features/settings/viewmodels/useNamedModels';
import { MOST_ANSWERS, type Mixture, mixtures, toName, withMixture, withoutMixture } from '../domain/mixtures';

function NewMixture({ models, taken, onAdd, onCancel }: {
  models: readonly NamedModel[];
  taken: readonly string[];
  onAdd: (mixture: Mixture) => void;
  onCancel: () => void;
}) {
  const s = t().settings.model.mixtures;
  const [typed, setTyped] = useState('');
  const [answers, setAnswers] = useState<readonly string[]>([]);
  const [final, setFinal] = useState('');
  // It opens at the end of the page, half out of sight.
  const form = useRef<HTMLFormElement>(null);
  useEffect(() => {
    // In braces: newer Chrome answers with a promise, which React would call as a clean-up.
    form.current?.scrollIntoView({ block: 'nearest' });
  }, []);
  const name = toName(typed);
  const isTaken = taken.includes(name);
  const ready = name !== '' && !isTaken && answers.length > 1 && final !== '';
  return (
    <form
      ref={form}
      className="mt-3 grid gap-4 rounded-xl bg-surface-raised p-4 shadow-[inset_0_0_0_1px_var(--stroke-secondary)]"
      onSubmit={(e) => {
        e.preventDefault();
        if (ready) onAdd({ name, answers, final });
      }}
    >
      <div>
        <p className="mb-1 text-sm font-medium text-text-primary">{s.name}</p>
        <TextInput label={s.name} value={typed} placeholder={s.nameExample} onChange={setTyped} />
        {isTaken && <p role="alert" className="mt-1 text-[13px] text-danger">{s.taken}</p>}
      </div>
      <div>
        <p className="mb-1 text-sm font-medium text-text-primary">{s.answers}</p>
        {answers.length > 0 && (
          <ul className="mb-2 flex flex-wrap gap-1.5">
            {answers.map((id) => (
              <li key={id} className="flex h-8 items-center gap-1 rounded-md bg-hover pr-1 pl-3 text-[13px] text-text-primary">
                {modelName(id)}
                <button
                  type="button"
                  aria-label={s.without(modelName(id))}
                  className="grid size-6 cursor-pointer place-items-center rounded text-text-secondary hover:text-text-primary"
                  onClick={() => setAnswers(answers.filter((a) => a !== id))}
                >
                  <CloseIcon className="size-3.5" />
                </button>
              </li>
            ))}
          </ul>
        )}
        <SelectField
          label={s.addModel}
          value=""
          placeholder={s.addModel}
          options={[{ value: '', label: s.addModel }, ...models.filter((m) => !answers.includes(m.value))]}
          disabled={answers.length >= MOST_ANSWERS}
          onChange={(id) => id !== '' && setAnswers([...answers, id])}
        />
      </div>
      <div>
        <p className="mb-1 text-sm font-medium text-text-primary">{s.final}</p>
        <SelectField
          label={s.final}
          value={final}
          placeholder={s.choose}
          options={[{ value: '', label: s.choose }, ...models]}
          onChange={setFinal}
        />
      </div>
      <div className="flex gap-2">
        <Button type="submit" size="sm" disabled={!ready}>{s.add}</Button>
        <Button size="sm" variant="ghost" onClick={onCancel}>{t().settings.mcp.cancel}</Button>
      </div>
    </form>
  );
}

export function MixturesSection({ cfg, models }: { cfg: ConfigState; models: readonly NamedModel[] }) {
  const s = t().settings.model.mixtures;
  const [adding, setAdding] = useState(false);
  const raw = cfg.get('mom');
  const all = mixtures(raw);
  const saving = cfg.savingPath === 'mom';
  return (
    <>
      <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
      <p className="mt-0.5 max-w-[62ch] text-[13px] text-pretty text-text-secondary">{s.about}</p>
      {all.length > 0 && (
        <ul className="mt-2">
          {all.map(({ name, answers, final }) => (
            <li key={name} className="flex items-center gap-4 py-2.5">
              <div className="min-w-0 flex-1">
                <p className="text-sm font-[580] text-text-primary">{name}</p>
                <p className="mt-0.5 text-[13px] text-text-secondary">
                  {s.line(new Intl.ListFormat(undefined, { type: 'conjunction' }).format(answers.map(modelName)), modelName(final))}
                </p>
              </div>
              <Button size="sm" variant="ghost" disabled={saving} aria-label={s.without(name)} onClick={() => cfg.set('mom', withoutMixture(raw, name))}>
                {t().settings.mcp.remove}
              </Button>
            </li>
          ))}
        </ul>
      )}
      {adding ? (
        <NewMixture
          models={models}
          taken={all.map((m) => m.name)}
          onCancel={() => setAdding(false)}
          onAdd={(mixture) => {
            cfg.set('mom', withMixture(raw, mixture));
            setAdding(false);
          }}
        />
      ) : (
        <Button size="sm" variant="secondary" className="mt-3" disabled={saving || models.length < 2} onClick={() => setAdding(true)}>
          <PlusIcon className="size-4" />
          {s.new}
        </Button>
      )}
    </>
  );
}
