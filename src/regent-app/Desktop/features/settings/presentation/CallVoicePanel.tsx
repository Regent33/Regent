'use client';
// Settings → Voice → Call voice: which voice the call speaks with, and for a
// hosted one its keys, voice, model and a test. Thin: state lives in
// useCallVoice.
import { placeLanguage, t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CallVoiceKeys } from '@/features/settings/presentation/CallVoiceKeys';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import { useCallVoice, voiceLabel } from '@/features/settings/viewmodels/useCallVoice';

export function CallVoicePanel() {
  const s = t().settings.callVoice;
  const vm = useCallVoice();
  const { status, provider } = vm;
  if (status === undefined) {
    return vm.error === undefined ? null : <p className="py-1 text-xs text-danger">{vm.error}</p>;
  }
  const label = provider?.label ?? '';
  const fill = (text: string) => text.replace('{provider}', label).replace('{var}', provider?.key_var ?? '');
  // The saved voice may not be in the list (yet): keep it pickable.
  const listed = vm.voices ?? [];
  const voiceOptions = [
    ...(status.voice !== '' && !listed.some((v) => v.id === status.voice)
      ? [{ value: status.voice, label: status.voice }]
      : []),
    ...listed.map((v) => ({ value: v.id, label: voiceLabel(v) })),
  ];

  return (
    <div className="mt-6">
      <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
      <p className="mt-1 text-xs text-text-tertiary">{s.hint}</p>
      <FieldRow
        label={s.providerLabel}
        description={vm.hosted ? fill(s.privacy) : s.kokoroNote}
        control={
          <SelectField
            label={s.providerLabel}
            value={status.provider}
            disabled={vm.busy}
            options={status.providers.map((p) => ({ value: p.id, label: p.label }))}
            onChange={vm.setProvider}
          />
        }
      />
      {typeof provider?.ends === 'string' && (
        <p className="py-2 text-xs text-text-secondary">
          {fill(s.ends).replace('{day}', new Date(provider.ends).toLocaleDateString(placeLanguage(), { dateStyle: 'long', timeZone: 'UTC' }))}
        </p>
      )}
      {vm.hosted && <CallVoiceKeys vm={vm} />}
      {vm.hosted && provider?.has_key === false && (
        <p className="py-2 text-xs text-text-secondary">{fill(s.noKey)}</p>
      )}
      {vm.hosted && provider?.has_key === true && (
        <>
          <FieldRow
            label={s.voiceLabel}
            description={
              vm.voices === undefined ? s.voicesLoading : listed.length === 0 ? s.voicesNone : undefined
            }
            control={
              <SelectField
                label={s.voiceLabel}
                value={status.voice}
                placeholder={s.voicePick}
                disabled={vm.busy || vm.voices === undefined}
                options={voiceOptions}
                onChange={vm.setVoice}
              />
            }
          />
          {provider.models.length > 1 && (
            <FieldRow
              label={s.modelLabel}
              control={
                <SelectField
                  label={s.modelLabel}
                  value={status.model || (provider.models[0] ?? '')}
                  disabled={vm.busy}
                  options={provider.models.map((m) => ({ value: m, label: m }))}
                  onChange={vm.setModel}
                />
              }
            />
          )}
          <FieldRow
            label={s.testLabel}
            description={vm.test?.text ?? fill(s.testHint)}
            control={
              <Button size="sm" disabled={vm.busy || status.voice === ''} onClick={vm.runTest}>
                {s.testButton}
              </Button>
            }
          />
          <p className="py-1 text-xs text-text-tertiary">{fill(s.fallback)}</p>
        </>
      )}
      {vm.error !== undefined && <p className="py-1 text-xs text-danger">{vm.error}</p>}
    </div>
  );
}
