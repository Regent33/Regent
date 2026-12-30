import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { FieldRow, SelectField, TextInput } from './primitives';
import { useLiveVoice } from '../viewmodels/useLiveVoice';

export function LiveVoicePanel() {
  const s = t().settings.liveVoice;
  const vm = useLiveVoice();
  const { status, selected } = vm;
  const busy = vm.busy || vm.testing;
  const active = status?.models.find(m => m.id === status.model);
  return (
    <section className="mt-6 border-t border-stroke-tertiary pt-5" aria-label={s.title} aria-busy={busy}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
        <span className="text-xs text-text-secondary">
          {status?.invalid ? s.invalid : active ? active.label : status ? s.off : ''}
        </span>
      </div>
      <p className="mt-1 text-xs leading-relaxed text-text-secondary">{s.hint}</p>
      {status && <>
        <FieldRow label={s.modelLabel} description={selected
          ? s.audio.replace('{provider}', selected.provider)
            .replace('{in}', String(selected.input_hz / 1000)).replace('{out}', String(selected.output_hz / 1000))
          : s.modelNone}
          control={<SelectField label={s.modelLabel} value={vm.model} disabled={busy} onChange={vm.choose}
            options={[{ value: 'off', label: s.modelOff },
              ...status.models.map(m => ({ value: m.id, label: m.label }))]} />} />
        {selected && selected.keys.length > 0 && (
          <FieldRow label={s.keyLabel} description={s.keyHint}
            control={<SelectField label={s.keySelect} value={String(vm.slot)} disabled={busy}
              onChange={value => vm.setSlot(Number(value))}
              options={selected.keys.map(k => ({ value: String(k.slot), label: s.slot.replace('{n}', String(k.slot)).replace('{masked}', k.masked ?? '') }))} />} />
        )}
        {selected?.workspace && <FieldRow label={s.workspaceLabel} control={<TextInput label={s.workspaceId}
          value={vm.workspace} placeholder={s.workspaceId} disabled={busy} onChange={vm.setWorkspace} />} />}
        {selected?.local && <FieldRow label={s.addressLabel}
          description={s.addressHint}
          control={<TextInput label={s.addressInput} value={vm.workspace} disabled={busy} onChange={vm.setWorkspace}
            placeholder={s.addressPlaceholder} />} />}
        {vm.missing && <p role="status" className="py-2 text-xs text-text-secondary">
          {s.noKey.replace('{var}', selected?.key_var ?? '')}
        </p>}
        <div className="mt-2 flex flex-wrap items-center justify-end gap-3">
          {vm.notice && <span className="text-xs text-text-secondary" role="status">{vm.notice}</span>}
          {(vm.canTest || vm.testing) && (
            <Button size="sm" disabled={busy} onClick={() => void vm.testConnection()}>
              {vm.testing ? s.checking : selected?.local ? s.test : s.testPaid}
            </Button>
          )}
          <Button size="sm" disabled={!vm.canApply || busy} onClick={() => void vm.apply()}>
            {vm.busy ? s.saving : selected?.local ? s.useLocal : selected ? s.useCloud : s.useStandard}
          </Button>
        </div>
      </>}
      {vm.error && <p role="alert" className="py-1 text-xs text-danger">{vm.error}</p>}
    </section>
  );
}
