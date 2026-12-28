'use client';
// A model of its own for work behind the chats: a cheap one for summaries, a
// strong one to learn with. Unset, the chat's model does it. The terminal has
// the same as `regent model jobs`.
import { t } from '@/shared/i18n/t';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import type { ConfigState } from '@/features/settings/viewmodels/useConfig';
import { type NamedModel, named } from '@/features/settings/viewmodels/useNamedModels';

const SAME = '';
const JOBS = ['summary', 'agents', 'review'] as const;

export function AuxiliaryModelsSection({ cfg, models }: { cfg: ConfigState; models: readonly NamedModel[] }) {
  const s = t().settings.model.jobs;
  return JOBS.map((job) => {
    const path = `model.${job}`;
    const own = cfg.get(path);
    const value = typeof own === 'string' ? own.trim() : SAME;
    const options = [
      { value: SAME, label: s.same },
      // One set in the terminal that no list has stays the one that is shown.
      ...(value !== SAME && !models.some((m) => m.value === value) ? [named(value)] : []),
      ...models,
    ];
    return (
      <FieldRow
        key={job}
        label={s[job].label}
        description={s[job].hint}
        control={
          <SelectField
            label={s[job].label}
            value={value}
            options={options}
            disabled={cfg.savingPath === path}
            onChange={(next) => cfg.set(path, next === SAME ? null : next)}
          />
        }
      />
    );
  });
}
