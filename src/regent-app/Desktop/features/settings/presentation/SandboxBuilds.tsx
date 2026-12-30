'use client';
// The projects whose own builds and tests run outside the Windows sandbox. A
// card in a chat adds one; here it is taken back.
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import type { SandboxStatus } from '../data/sandbox';
import type { SandboxState } from '../viewmodels/useSandbox';

export function SandboxBuilds({ vm, status }: { vm: SandboxState; status: SandboxStatus }) {
  const s = t().settings.safety.sandbox;
  const folders = status.builds_outside ?? [];
  // `labels` is null everywhere but on Windows, where alone this is needed.
  if (folders.length === 0 && status.labels === null) return null;
  return (
    <>
      <h4 className="mt-5 text-sm font-medium text-text-primary">{s.builds}</h4>
      <p className="mt-1 text-xs text-text-secondary">{s.buildsHint}</p>
      {folders.length === 0 && <p className="mt-2 text-xs text-text-tertiary">{s.noBuilds}</p>}
      <ul className="mt-2 max-h-60 overflow-y-auto">
        {folders.map((folder) => (
          <li key={folder} className="flex items-center justify-between gap-2 py-0.5">
            <bdi className="font-mono text-xs text-text-primary">{folder}</bdi>
            <Button
              variant="ghost"
              size="sm"
              aria-label={`${s.remove}: ${folder}`}
              disabled={vm.busy}
              onClick={() => vm.run({ type: 'builds_off', folder })}
            >
              {s.remove}
            </Button>
          </li>
        ))}
      </ul>
    </>
  );
}
