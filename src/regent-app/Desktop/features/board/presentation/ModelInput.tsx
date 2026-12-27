'use client';
// The model of an agent: one that Regent has, or the chat's own. One that isn't
// in the list (written in the terminal) stays in it while it is picked.
import { useEffect, useState } from 'react';
import { SelectField } from '@/features/settings/presentation/primitives';
import { deaconRead } from '@/shared/infrastructure/rpc/client';
import { displayModel } from '@/shared/ui/displayModel';

type Row = { readonly id?: unknown; readonly display_name?: unknown };
interface Option {
  readonly value: string;
  readonly label: string;
}

export function modelOptions(rows: readonly Row[], picked: string, same: string): readonly Option[] {
  const known = rows.flatMap(({ id, display_name }): Option[] =>
    typeof id === 'string' ? [{ value: id, label: displayModel(typeof display_name === 'string' ? display_name : id) }] : [],
  );
  const odd = picked === '' || known.some((o) => o.value === picked) ? [] : [{ value: picked, label: picked }];
  return [{ value: '', label: same }, ...odd, ...known];
}

export function ModelInput({ value, label, same, onChange }: { value: string; label: string; same: string; onChange: (model: string) => void }) {
  const [rows, setRows] = useState<readonly Row[]>([]);
  useEffect(
    () =>
      deaconRead<readonly Row[]>('model.list', {}, (r) => {
        if (r.ok && Array.isArray(r.value)) setRows(r.value);
      }),
    [],
  );
  return <SelectField label={label} value={value} options={modelOptions(rows, value, same)} onChange={onChange} />;
}
