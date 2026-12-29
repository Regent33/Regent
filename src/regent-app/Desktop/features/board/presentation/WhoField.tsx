'use client';
// Who does a card: nobody yet, Regent himself, or one of the agents.
import { t } from '@/shared/i18n/t';
import { SelectField } from '@/features/settings/presentation/primitives';
import { REGENT } from '../domain/cards';
import { personName } from '@/shared/ui/personName';

export function WhoField({ value, names, disabled, onChange }: {
  value: string;
  names: readonly string[];
  disabled?: boolean;
  onChange: (who: string) => void;
}) {
  const s = t().board.kanban;
  // An agent that was deleted still stands on its cards.
  const gone = value !== '' && value !== REGENT && !names.includes(value) ? [value] : [];
  return (
    <label className="block">
      <span className="text-sm font-medium text-text-primary">{s.who}</span>
      <span className="mt-1 block">
        <SelectField
          label={s.who}
          value={value}
          disabled={disabled}
          options={[
            { value: '', label: s.nobody },
            { value: REGENT, label: s.regent },
            ...[...names, ...gone].filter((name) => name !== REGENT).map((name) => ({ value: name, label: personName(name) })),
          ]}
          onChange={onChange}
        />
      </span>
    </label>
  );
}
