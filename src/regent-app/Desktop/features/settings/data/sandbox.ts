import { validVmSetup, type VmSetup } from '../../../../../shared/contracts/sandboxVm';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { err, failure, ok, type Result } from '@/shared/kernel/result';

export interface SessionTier {
  readonly tier: 'host' | 'vm' | 'native' | null;
  readonly why: string;
}

// sandbox.status and every successful edit return the same complete snapshot.
export interface SandboxStatus {
  readonly enabled: boolean;
  readonly vm: boolean;
  readonly local: SessionTier;
  readonly chat_platform: SessionTier;
  readonly native: { ready: boolean; hint: string | null };
  readonly vm_tier: { ready: boolean; why: string };
  readonly vm_setup?: VmSetup | null;
  readonly removed?: readonly string[];
  readonly limits: string;
  readonly network_ceiling: string;
  readonly allow_domains: readonly string[];
  readonly blocked: readonly { host: string; port: number; at_ms: number }[];
  readonly labels: boolean | null;
}

export type SandboxAction =
  | { type: 'status' | 'unlabel' }
  | { type: 'vm_setup'; source: string; files: VmSetup['files'] }
  | { type: 'vm_remove' }
  | { type: 'enabled' | 'vm'; value: boolean }
  | { type: 'allow' | 'deny'; domain: string };

function validTier(value: SessionTier | undefined): boolean {
  return typeof value?.why === 'string'
    && (value.tier === null || ['host', 'vm', 'native'].includes(value.tier));
}

function validStatus(value: unknown): value is SandboxStatus {
  const s = value as Partial<SandboxStatus> | null;
  return typeof s?.enabled === 'boolean' && typeof s.vm === 'boolean'
    && validTier(s.local) && validTier(s.chat_platform)
    && typeof s.native?.ready === 'boolean'
    && (s.native.hint === null || typeof s.native.hint === 'string')
    && typeof s.vm_tier?.ready === 'boolean' && typeof s.vm_tier.why === 'string'
    && (s.vm_setup == null || validVmSetup(s.vm_setup))
    && (s.removed === undefined || (Array.isArray(s.removed) && s.removed.every(p => typeof p === 'string')))
    && typeof s.limits === 'string' && typeof s.network_ceiling === 'string'
    && (s.labels === null || typeof s.labels === 'boolean')
    && Array.isArray(s.allow_domains) && s.allow_domains.every(d => typeof d === 'string')
    && Array.isArray(s.blocked) && s.blocked.every(b =>
      typeof b?.host === 'string' && Number.isInteger(b.port) && Number.isFinite(b.at_ms));
}

type Request = (method: string, params: Record<string, unknown>) => Promise<Result<unknown>>;

export async function requestSandbox(
  action: SandboxAction,
  request: Request = deaconRequest,
): Promise<Result<SandboxStatus>> {
  const params = 'value' in action ? { kind: 'local', [action.type]: action.value }
    : action.type === 'vm_setup' ? { source: action.source, files: action.files, confirm: true }
    : action.type === 'vm_remove' ? { confirm: true }
    : 'domain' in action ? { domain: action.domain.trim() } : {};
  const result = await request('value' in action ? 'sandbox.set' : 'sandbox.' + action.type, params);
  if (!result.ok) return result;
  return validStatus(result.value)
    ? ok(result.value)
    : err(failure('invalid-status', 'Invalid sandbox status'));
}
