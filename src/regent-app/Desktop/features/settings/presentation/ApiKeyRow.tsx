'use client';
// One env-key row. Set: masked preview + Replace/Remove. Unset (or Replacing):
// a password input + Save. The raw key is never rendered — only the deacon's
// masked preview. Save clears the draft immediately so it can't linger.
import { useState } from 'react';
import { Button } from '@/shared/ui/Button';
import { Loader } from '@/shared/ui/Loader';
import { t } from '@/shared/i18n/t';
import { FieldRow, TextInput } from '@/features/settings/presentation/primitives';
import type { EnvKey } from '@/features/settings/viewmodels/useApiKeys';
import { keyHintLine, oddKey } from '@/features/settings/domain/keyHint';
import { type KeyCheck, canCheck, checkLine } from '@/features/settings/domain/keyCheck';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { openExternal } from '@/shared/infrastructure/opener';

export function ApiKeyRow({
  entry,
  saving,
  onSave,
  onRemove,
  addSlotName,
}: {
  entry: EnvKey;
  saving: boolean;
  onSave: (name: string, value: string) => void;
  onRemove: (name: string) => void;
  /** Next free numbered slot (`<BASE>_2`…) — enables the "Add key" affordance
   * on a set base row so one provider can hold multiple keys. */
  addSlotName?: string;
}) {
  const s = t().settings.apiKeys;
  const [replacing, setReplacing] = useState(false);
  const [addingSlot, setAddingSlot] = useState(false);
  const [draft, setDraft] = useState('');
  const [removing, setRemoving] = useState(false);
  const [checking, setChecking] = useState(false);
  const [checked, setChecked] = useState<{ text: string; good: boolean }>();
  const check = () => {
    setChecking(true);
    setChecked(undefined);
    void deaconRequest<KeyCheck>('env.check', { name: entry.name }).then((r) => {
      setChecking(false);
      setChecked(r.ok ? checkLine(r.value) : { text: r.error.message, good: false });
    });
  };

  const [odd, setOdd] = useState(false);
  const commit = () => {
    if (draft.trim() === '') return;
    // Asked once: the second Save saves it as it is.
    if (!odd && oddKey(entry, draft)) return setOdd(true);
    setOdd(false);
    onSave(addingSlot && addSlotName !== undefined ? addSlotName : entry.name, draft.trim());
    setDraft('');
    setReplacing(false);
    setAddingSlot(false);
    setChecked(undefined);
  };

  const editing = !entry.set || replacing || addingSlot;

  const control = editing ? (
    <div className="flex items-center gap-2">
      <TextInput
        label={entry.label}
        type="password"
        value={draft}
        placeholder={s.placeholder}
        disabled={saving}
        onChange={(next) => {
          setDraft(next);
          setOdd(false);
        }}
        onKeyDown={(e) => {
          if (e.key === 'Enter') commit();
        }}
      />
      <Button size="sm" onClick={commit} disabled={draft.trim() === '' || saving}>
        {saving ? <Loader /> : s.save}
      </Button>
      {entry.set && (
        <Button
          size="sm"
          variant="ghost"
          onClick={() => {
            setReplacing(false);
            setAddingSlot(false);
            setDraft('');
          }}
        >
          {s.cancel}
        </Button>
      )}
    </div>
  ) : removing ? (
    // Cancel is where Remove was, so a double click removes nothing.
    <div className="flex items-center gap-2">
      <span className="text-xs whitespace-nowrap text-text-secondary">{s.removeAsk}</span>
      <Button size="sm" variant="danger" onClick={() => { setRemoving(false); onRemove(entry.name); }}>
        {s.remove}
      </Button>
      <Button size="sm" variant="ghost" className="min-w-24" onClick={() => setRemoving(false)}>
        {s.cancel}
      </Button>
    </div>
  ) : (
    <div className="flex items-center gap-2">
      <code className="min-w-0 truncate text-xs text-text-tertiary">{entry.masked ?? s.set}</code>
      {canCheck(entry.name) && (
        <Button size="sm" variant="ghost" onClick={check} disabled={saving || checking}>
          {checking ? <Loader /> : s.check.button}
        </Button>
      )}
      <Button size="sm" variant="secondary" onClick={() => setReplacing(true)} disabled={saving}>
        {s.replace}
      </Button>
      <Button size="sm" variant="ghost" onClick={() => setRemoving(true)} disabled={saving}>
        {saving ? <Loader /> : s.remove}
      </Button>
      {addSlotName !== undefined && (
        <Button
          size="sm"
          variant="ghost"
          aria-label={s.addKey}
          title={s.addKey}
          className="shrink-0 px-1.5"
          onClick={() => setAddingSlot(true)}
          disabled={saving}
        >
          +
        </Button>
      )}
    </div>
  );

  // What to paste: the provider's key shape and where to get one (numbered
  // slots repeat their base row, so only the base row says it).
  const hint = /_\d+$/.test(entry.name) ? undefined : keyHintLine(entry);
  const description =
    hint === undefined && entry.set && checked === undefined ? undefined : (
      <>
        {odd && (
          <span role="alert" className="block text-danger">
            {s.odd}
          </span>
        )}
        {checked !== undefined && (
          <span role="status" className={`block ${checked.good ? 'text-text-secondary' : 'text-danger'}`}>
            {checked.text}
          </span>
        )}
        {!entry.set && <span className="block">{s.unset}</span>}
        {hint !== undefined && <span>{hint.text} </span>}
        {hint?.url !== undefined && (
          <button
            type="button"
            className="cursor-pointer text-accent-hover underline-offset-2 hover:underline"
            onClick={() => openExternal(hint.url)}
          >
            {t().settings.localModels.keys.getKey}
          </button>
        )}
      </>
    );

  return <FieldRow label={entry.label} description={description} control={control} />;
}
