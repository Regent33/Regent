'use client';
import { SandboxBuilds } from './SandboxBuilds';
import { SandboxVm } from './SandboxVm';
import { t } from '@/shared/i18n/t';
import { Button } from '@/shared/ui/Button';
import { ConfirmDialog } from '@/shared/ui/ConfirmDialog';
import { ErrorState } from '@/shared/ui/ErrorState';
import { Loader } from '@/shared/ui/Loader';
import { Switch } from '@/shared/ui/Switch';
import type { SandboxStatus, SessionTier } from '../data/sandbox';
import type { SandboxState } from '../viewmodels/useSandbox';
import { FieldRow, TextInput } from './primitives';

function TierRow({ label, session }: { label: string; session: SessionTier }) {
  const s = t().settings.safety.sandbox;
  const warning = session.tier === null || session.tier === 'host';
  return (
    <FieldRow
      label={label}
      description={session.why}
      control={
        <span className={`text-sm font-medium ${warning ? 'text-danger' : 'text-text-primary'}`}>
          {session.tier === null ? s.refused : s.tier[session.tier]}
        </span>
      }
    />
  );
}

function SandboxControls({ vm, status }: { vm: SandboxState; status: SandboxStatus }) {
  const s = t().settings.safety.sandbox;
  return (
    <>
      <div aria-live="polite">
        <TierRow label={s.local} session={status.local} />
        <TierRow label={s.chat} session={status.chat_platform} />
      </div>
      <FieldRow
        label={s.enabled}
        description={s.enabledHint}
        control={
          <Switch
            label={s.enabled}
            checked={status.enabled}
            disabled={vm.busy}
            onChange={value => vm.run({ type: 'enabled', value })}
          />
        }
      />
      <FieldRow
        label={s.preferVm}
        description={s.preferenceHint}
        control={
          <Switch
            label={s.preferVm}
            checked={status.vm}
            disabled={vm.busy || !status.enabled}
            onChange={value => vm.run({ type: 'vm', value })}
          />
        }
      />
      <div className="mt-2 space-y-1 text-xs text-text-secondary">
        <p>{status.vm_tier.ready ? s.vmReady : `${s.vmMissing} · ${status.vm_tier.why}`}</p>
        <p>{status.native.ready ? s.nativeReady : [s.nativeMissing, status.native.hint].filter(Boolean).join(' · ')}</p>
      </div>
      <details className="mt-4">
        <summary className="cursor-pointer text-sm font-medium text-text-primary">{s.details}</summary>
        <SandboxVm vm={vm} status={status} />
        {status.labels !== null && (
          <FieldRow
            label={s.labels}
            description={status.labels ? s.labelsActive : s.labelsInactive}
            control={status.labels && (
              <Button size="sm" variant="secondary" disabled={vm.busy} onClick={() => vm.run({ type: 'unlabel' })}>
                {s.unlabel.confirm}
              </Button>
            )}
          />
        )}
        <h4 className="mt-5 text-sm font-medium text-text-primary">{s.limits}</h4>
        <p className="mt-1 text-xs leading-relaxed text-text-secondary">{status.limits}</p>
        <h4 className="mt-4 text-sm font-medium text-text-primary">{s.network}</h4>
        <p className="mt-1 text-xs leading-relaxed text-text-secondary">{status.network_ceiling}</p>
      </details>
    </>
  );
}

function SandboxNetwork({ vm, status }: { vm: SandboxState; status: SandboxStatus }) {
  const s = t().settings.safety.sandbox;
  const domain = vm.domain.trim();
  return (
    <>
      <h4 className="mt-5 text-sm font-medium text-text-primary">{s.domains}</h4>
      <p className="mt-1 text-xs text-text-secondary">{s.domainHint}</p>
      <form
        className="mt-2 flex items-center gap-2"
        onSubmit={event => {
          event.preventDefault();
          if (domain) vm.run({ type: 'allow', domain });
        }}
      >
        <TextInput
          label={s.domain}
          placeholder={s.placeholder}
          value={vm.domain}
          onChange={vm.setDomain}
          disabled={vm.busy}
        />
        <Button type="submit" size="sm" disabled={vm.busy || !domain}>{s.allow}</Button>
      </form>
      {vm.domainError && <ErrorState compact description={vm.domainError} />}
      {status.allow_domains.length === 0 ? (
        <p className="mt-2 text-xs text-text-tertiary">{s.noneAllowed}</p>
      ) : (
        <ul className="mt-2 max-h-60 overflow-y-auto">
          {status.allow_domains.map((entry, index) => (
            <li key={`${index}-${entry}`} className="flex items-center justify-between gap-2 py-0.5">
              <bdi className="font-mono text-xs text-text-primary">{entry}</bdi>
              <Button
                variant="ghost"
                size="sm"
                aria-label={s.removeDomain.replace('{domain}', entry)}
                disabled={vm.busy}
                onClick={() => vm.run({ type: 'deny', domain: entry })}
              >
                {s.remove}
              </Button>
            </li>
          ))}
        </ul>
      )}
      <h4 className="mt-5 text-sm font-medium text-text-primary">{s.blocked}</h4>
      {status.blocked.length === 0 ? (
        <p className="mt-1 text-xs text-text-tertiary">{s.noneBlocked}</p>
      ) : (
        <ul className="mt-2 max-h-60 space-y-1 overflow-y-auto text-xs text-text-secondary">
          {status.blocked.map(({ host, port, at_ms }, index) => (
            <li key={`${at_ms}-${index}`} className="flex flex-wrap justify-between gap-x-3">
              <bdi className="font-mono">{host.includes(':') ? `[${host}]` : host}:{port}</bdi>
              <time>{new Date(at_ms).toLocaleString()}</time>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

export function SandboxPanel({ vm }: { vm: SandboxState }) {
  const s = t().settings.safety.sandbox;
  const pending = vm.pending && s[vm.pending];
  return (
    <section aria-label={s.title} className="mt-6 [overflow-wrap:anywhere]">
      <div className="flex items-center justify-between gap-2">
        <h3 className="text-[15px] font-[620] text-text-primary">{s.title}</h3>
        <Button size="sm" variant="ghost" disabled={vm.busy} onClick={() => vm.run({ type: 'status' })}>
          {s.refresh}
        </Button>
      </div>
      {vm.busy && <Loader />}
      {vm.error !== undefined && <ErrorState compact description={vm.error} />}
      {vm.status && <SandboxControls vm={vm} status={vm.status} />}
      {vm.status && <SandboxBuilds vm={vm} status={vm.status} />}
      {vm.status && <SandboxNetwork vm={vm} status={vm.status} />}
      {pending && (
        <ConfirmDialog
          title={pending.title}
          description={pending.description}
          confirmLabel={pending.confirm}
          cancelLabel={s.cancel}
          onConfirm={vm.confirm}
          onCancel={vm.cancel}
        />
      )}
    </section>
  );
}
