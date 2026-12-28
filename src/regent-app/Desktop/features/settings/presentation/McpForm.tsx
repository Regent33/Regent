'use client';
import definitions from '../../../../../shared/contracts/mcpPresets.json';
import { useEffect, useRef } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ErrorState } from '@/shared/ui/ErrorState';
import type { McpDraft } from '../domain/mcp';
import type { McpState } from '../viewmodels/useMcp';
import { FieldRow, SelectField, TextInput } from './primitives';

/** "My recipes" as the engine keeps it, while it is typed. */
const asName = (typed: string) => typed.trimStart().toLowerCase().replace(/\s+/g, '-');

export function McpForm({ vm, draft, disabled }: { vm: McpState; draft: McpDraft; disabled: boolean }) {
  const s = t().settings.mcp;
  const form = useRef<HTMLFormElement>(null);
  const def = definitions.find(p => p.id === draft.name && p.status === 'setup_required');
  useEffect(() => {
    form.current?.scrollIntoView({ block: 'nearest' });
    form.current?.querySelector<HTMLInputElement>('input')?.focus({ preventScroll: true });
  }, []);
  const local = draft.transport === 'stdio';
  const input = (key: Exclude<keyof McpDraft, 'transport' | 'original'>, label: string, placeholder: string, hint?: string) => (
    <FieldRow
      label={label}
      description={hint}
      control={
        <TextInput label={label} value={draft[key]} placeholder={placeholder} disabled={disabled}
          onChange={value => vm.edit({ ...draft, [key]: key === 'name' ? asName(value) : value })} />
      }
    />
  );
  return (
    <form ref={form}
      aria-label={draft.original ? s.edit : s.custom}
      className="my-4 border-y border-stroke-secondary py-3"
      onSubmit={event => { event.preventDefault(); vm.addCustom(); }}
    >
      <h4 className="text-sm font-medium text-text-primary">{draft.original ? s.edit : def?.label ?? s.custom}</h4>
      {def?.hint && <p className="mt-1 text-xs text-text-secondary">{def.hint}</p>}
      <p className="mt-1 text-xs text-text-secondary">{s.noSecrets}</p>
      {input('name', s.name, s.nameExample)}
      <FieldRow
        label={s.transport}
        control={
          <SelectField
            label={s.transport}
            value={draft.transport}
            disabled={disabled}
            options={[{ value: 'http', label: s.http }, { value: 'stdio', label: s.stdio }]}
            onChange={value => vm.edit({ ...draft, transport: value === 'stdio' ? 'stdio' : 'http', target: '', args: '' })}
          />
        }
      />
      {local ? input('target', s.command, s.commandExample) : input('target', s.url, s.urlExample)}
      {local && input('args', s.args, s.argsExample)}
      {input('tools', s.allowed, s.toolsExample, s.toolsHint)}
      {vm.draftError && <ErrorState compact description={vm.draftError} />}
      <div className="mt-3 flex justify-end gap-2">
        <Button variant="secondary" size="sm" disabled={disabled} onClick={() => vm.edit()}>{s.cancel}</Button>
        <Button type="submit" size="sm" disabled={disabled}>{draft.original ? s.save : s.add}</Button>
      </div>
    </form>
  );
}
