'use client';
// Settings → Voice → Voice input: how Butler and Regent anywhere hear you.
// This computer (Parakeet and Whisper), or a hosted speech-to-text on your
// own keys. Thin: state lives in useCallChoice.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { CallVoiceKeys } from '@/features/settings/presentation/CallVoiceKeys';
import { FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import { useCallChoice } from '@/features/settings/viewmodels/callChoice';

const RPC = { get: 'voice.call_listen', set: 'voice.call_listen_set', test: 'voice.call_listen_test' };

export function CallListenPanel() {
  const s = t().settings.callListen;
  const vm = useCallChoice(RPC);
  const { status, provider } = vm;
  if (status === undefined) {
    return vm.error === undefined ? null : <p className="py-1 text-xs text-danger">{vm.error}</p>;
  }
  const label = provider?.label ?? '';
  const fill = (text: string) => text.replace('{provider}', label);
  const ready = vm.hosted && provider?.has_key === true;

  return (
    <div className="mt-6">
      <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
      <p className="mt-1 text-xs text-text-tertiary">{s.hint}</p>
      <FieldRow
        label={s.providerLabel}
        description={vm.hosted ? fill(s.privacy) : s.whisperNote}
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
      {!vm.hosted && (provider?.models.length ?? 0) > 1 && (
        <FieldRow
          label={s.localLabel}
          description={s.localHint}
          control={
            <SelectField
              label={s.localLabel}
              value={status.model === 'whisper' ? 'whisper' : 'auto'}
              disabled={vm.busy}
              options={[
                { value: 'auto', label: s.localAuto },
                { value: 'whisper', label: s.localWhisper },
              ]}
              onChange={vm.setModel}
            />
          }
        />
      )}
      {vm.hosted && <CallVoiceKeys vm={vm} />}
      {ready && provider !== undefined && (
        <>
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
              <Button size="sm" disabled={vm.busy} onClick={vm.runTest}>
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
