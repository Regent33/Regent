'use client';
// Settings → Voice → Call voice / Voice input → the hosted provider's keys: add, replace
// and remove them right here (the same rows as API Keys), pick which one
// speaks, and whether the next takes over when one is refused. Thin: state
// lives in useCallVoice.
import { t } from '@/shared/i18n/t';
import { Switch } from '@/shared/ui/Switch';
import { ApiKeyRow } from '@/features/settings/presentation/ApiKeyRow';
import { KeyPickerField } from '@/features/settings/presentation/KeyPickerField';
import { FieldRow } from '@/features/settings/presentation/primitives';
import {
  type CallChoiceModel,
  keyInUse,
  keyRows,
  nextKeyVar,
} from '@/features/settings/viewmodels/callChoice';

export function CallVoiceKeys({ vm }: { vm: CallChoiceModel }) {
  const s = t().settings.callVoice;
  const { provider, status } = vm;
  if (provider === undefined || provider.key_var === null || status === undefined) return null;
  const slots = provider.keys ?? [];
  const addSlot = nextKeyVar(provider);
  return (
    <>
      {keyRows(provider).map((entry, i) => (
        <ApiKeyRow
          key={entry.name}
          entry={entry}
          saving={vm.savingKey === entry.name || (i === 0 && vm.savingKey === addSlot)}
          onSave={vm.saveKey}
          onRemove={vm.removeKey}
          addSlotName={i === 0 && entry.set ? addSlot : undefined}
        />
      ))}
      {slots.length > 1 && (
        <>
          <FieldRow
            label={s.keyLabel}
            description={s.keyHint}
            control={
              <KeyPickerField
                slots={slots}
                value={keyInUse(status, provider)}
                onSelect={vm.setKey}
                label={s.keyLabel}
              />
            }
          />
          <FieldRow
            label={s.switchLabel}
            description={s.switchHint}
            control={
              <Switch
                checked={status.switch !== false}
                disabled={vm.busy}
                onChange={vm.setSwitch}
                label={s.switchLabel}
              />
            }
          />
        </>
      )}
    </>
  );
}
