'use client';
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import type { SandboxState } from '../viewmodels/useSandbox';
import type { SandboxAction, SandboxStatus } from '../data/sandbox';
import { TextInput } from './primitives';

export function SandboxVm({ vm, status }: { vm: SandboxState; status: SandboxStatus }) {
  const s = t().settings.safety.sandbox;
  const [folder, setFolder] = useState('');
  const [pending, setPending] = useState<Extract<SandboxAction, { type: 'vm_setup' | 'vm_remove' }>>();
  const setup = status.vm_setup;
  if (!setup) return null;
  const label = setup.installed ? s.removeVm : s.setupVm;
  const source = folder.trim();
  const blocked = vm.busy || !!vm.pending || (!setup.installed && !source);
  return (
    <div className="mt-4 rounded-lg border border-border p-3">
      <h4 className="text-sm font-medium text-text-primary">{s.vmFiles}</h4>
      <p className="mt-1 text-xs text-text-secondary">{s.vmAccess}</p>
      <ul className="my-3 space-y-2 text-xs text-text-secondary">
        {setup.files.map(file => (
          <li key={file.name}>
            <span className="font-medium text-text-primary">{file.name}</span> · {file.bytes.toLocaleString()} {s.bytes}
            <code className="block break-all select-text">SHA-256 {file.sha256}</code>
          </li>
        ))}
      </ul>
      {!setup.installed && (
        <TextInput label={s.vmFolder} placeholder={s.vmFolder} value={folder}
          onChange={setFolder} disabled={vm.busy} />
      )}
      <div className="mt-2">
        <Button size="sm" disabled={blocked} onClick={() => setPending(setup.installed
          ? { type: 'vm_remove' }
          : { type: 'vm_setup', source, files: setup.files })}>{label}</Button>
      </div>
      {pending && (
        <ConfirmDialog
          title={pending.type === 'vm_remove' ? s.removeVm : s.setupVm}
          description={pending.type === 'vm_remove' ? s.removeVmHint : s.setupVmHint(pending.source)}
          confirmLabel={pending.type === 'vm_remove' ? s.removeVm : s.setupVm}
          cancelLabel={s.cancel}
          onCancel={() => setPending(undefined)}
          onConfirm={() => { setPending(undefined); vm.run(pending); }}
        />
      )}
      {!!status.removed?.length && (
        <details className="mt-2 text-xs text-text-secondary">
          <summary>{s.removedVmFiles}</summary>
          {status.removed.map((line, i) => <p className="break-all" key={i}>{line}</p>)}
        </details>
      )}
    </div>
  );
}
