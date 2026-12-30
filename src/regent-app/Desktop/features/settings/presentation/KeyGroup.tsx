'use client';
// One folding group of API keys: a row for each key, and its numbered ones
// behind a fold of their own. Split from ApiKeysSection.tsx (file-size rule).
import { type ReactNode, useState } from 'react';
import { ChevronDownIcon } from '@/shared/ui/icons';
import { t } from '@/shared/i18n/t';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { Fold } from '@/features/settings/presentation/Fold';
import type { EnvKey } from '@/features/settings/viewmodels/useApiKeys';

const MAX_KEY_SLOTS = 8; // mirrors the deacon's MAX_KEY_SLOTS

/** Next free numbered slot for a base key, or undefined when full/numbered. */
function nextSlotName(base: string, all: readonly EnvKey[]): string | undefined {
  if (/_\d+$/.test(base)) return undefined; // numbered rows don't nest further
  for (let n = 2; n <= MAX_KEY_SLOTS; n++) {
    const name = `${base}_${n}`;
    if (!all.some((k) => k.name === name && k.set)) return name;
  }
  return undefined;
}

export function KeyGroupPanel({
  title,
  rows,
  defaultOpen,
  note,
  extra,
  savingName,
  onSave,
  onRemove,
}: KeyRowsProps & {
  title: string;
  defaultOpen: boolean;
  /** Caveat shown inside this panel only — see `noteFor`. */
  note?: string;
  /** Shown after the key rows. */
  extra?: ReactNode;
}) {
  return (
    <Fold title={title} count={rows.length} defaultOpen={defaultOpen}>
      {note !== undefined && <p className="mb-2 text-xs leading-relaxed text-text-tertiary">{note}</p>}
      <KeyRows rows={rows} savingName={savingName} onSave={onSave} onRemove={onRemove} />
      {extra}
    </Fold>
  );
}

interface KeyRowsProps {
  rows: readonly EnvKey[];
  savingName?: string;
  onSave: (name: string, value: string) => void;
  onRemove: (name: string) => void;
}

export function KeyRows({ rows, ...actions }: KeyRowsProps) {
  const bases = rows.filter((entry) => !/_\d+$/.test(entry.name));
  return bases.map((base) => <BaseKeyRows key={base.name} base={base} rows={rows} {...actions} />);
}

/** One base key + its numbered slots collapsed behind a SESSIONS-style
 * chevron (default collapsed) — expand to manage the extra keys. */
function BaseKeyRows({
  base,
  rows,
  savingName,
  onSave,
  onRemove,
}: KeyRowsProps & { base: EnvKey }) {
  const s = t().settings.apiKeys;
  const [expanded, setExpanded] = useState(false);
  const numbered = rows.filter((r) => new RegExp(`^${base.name}_\\d+$`).exec(r.name) !== null);
  return (
    <>
      <ApiKeyRow
        entry={base}
        saving={savingName === base.name}
        onSave={onSave}
        onRemove={onRemove}
        addSlotName={base.set ? nextSlotName(base.name, rows) : undefined}
      />
      {numbered.length > 0 && (
        <>
          <button
            type="button"
            aria-expanded={expanded}
            className="flex cursor-pointer items-center gap-1 px-2.5 py-0.5 text-xs font-[550] text-text-tertiary hover:text-text-secondary"
            onClick={() => setExpanded((v) => !v)}
          >
            <ChevronDownIcon className={`size-3 transition-transform ${expanded ? '' : '-rotate-90'}`} />
            {numbered.length} {s.moreKeys}
          </button>
          {expanded && (
            <div className="border-l border-stroke-tertiary pl-3">
              {numbered.map((entry) => (
                <ApiKeyRow
                  key={entry.name}
                  entry={entry}
                  saving={savingName === entry.name}
                  onSave={onSave}
                  onRemove={onRemove}
                />
              ))}
            </div>
          )}
        </>
      )}
    </>
  );
}
