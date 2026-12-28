'use client';
import { useCallback, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { requestSandbox, type SandboxAction, type SandboxStatus } from '../data/sandbox';

export interface SandboxState {
  readonly status?: SandboxStatus;
  readonly busy: boolean;
  readonly error?: string;
  readonly domainError?: string;
  readonly domain: string;
  readonly setDomain: (domain: string) => void;
  readonly run: (action: SandboxAction) => void;
  readonly pending?: 'disable' | 'unlabel';
  readonly confirm: () => void;
  readonly cancel: () => void;
}

export function useSandbox(): SandboxState {
  const [status, setStatus] = useState<SandboxStatus>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string>();
  const [domainError, setDomainError] = useState<string>();
  const [domain, setDomain] = useState('');
  const [pending, setPending] = useState<SandboxState['pending']>();
  const inFlight = useRef(false);

  // Never let a refresh overwrite an edit, or show a requested change as effective.
  const submit = useCallback(async (action: SandboxAction) => {
    if (inFlight.current) return;
    inFlight.current = true;
    setBusy(true);
    setError(undefined);
    setDomainError(undefined);
    const result = await requestSandbox(action);
    if (result.ok) {
      setStatus(result.value);
      if (action.type === 'allow') setDomain('');
    } else if (result.error.kind === 'rpc' && 'domain' in action) {
      setDomainError(result.error.message);
    } else {
      // A timeout can happen after a write. Require a fresh read before another change.
      setStatus(undefined);
      setError(result.error.kind === 'invalid-status'
        ? t().settings.safety.sandbox.invalidStatus : result.error.message);
    }
    inFlight.current = false;
    setBusy(false);
  }, []);

  useEffect(() => { void submit({ type: 'status' }); }, [submit]);

  function run(action: SandboxAction) {
    if (pending || busy) return;
    if (action.type === 'unlabel') return setPending('unlabel');
    if (action.type === 'enabled' && !action.value) return setPending('disable');
    void submit(action);
  }

  function confirm() {
    if (!pending) return;
    setPending(undefined);
    void submit(pending === 'unlabel' ? { type: 'unlabel' } : { type: 'enabled', value: false });
  }

  return {
    status, busy, error, domainError, domain, setDomain, run, pending, confirm,
    cancel: () => setPending(undefined),
  };
}
