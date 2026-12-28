// When "Hey Regent" may have the microphone: only turned on, agreed to, with
// Regent anywhere on, and while no conversation is open.
import type { AnywhereStatus } from '@/shared/infrastructure/voice/anywhere';

export function mayListen(saved: AnywhereStatus | null, inCall: boolean): boolean {
  return saved !== null && saved.wake && saved.enabled && saved.consent === 'allowed' && !inCall;
}
