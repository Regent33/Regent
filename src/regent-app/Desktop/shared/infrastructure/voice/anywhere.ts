// Regent anywhere's switch and first-time consent, kept by the deacon in
// .env so the App and the CLI share them, and applied to the shell's
// Ctrl + Alt hook here.
import { invoke } from '@tauri-apps/api/core';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';

export type Consent = 'allowed' | 'declined' | null;

export interface AnywhereStatus {
  readonly enabled: boolean;
  readonly consent: Consent;
  /** Saying "Hey Regent" opens it too. Off unless turned on. */
  readonly wake: boolean;
}

/** The App's windows tell each other when a setting here changes. */
const CHANGED = 'regent.anywhere.saved';

/** The saved settings; null when the deacon can't say. */
export async function tryReadAnywhere(): Promise<AnywhereStatus | null> {
  const r = await deaconRequest<AnywhereStatus>('voice.anywhere', {});
  return r.ok ? { ...r.value, wake: r.value.wake === true } : null;
}

/** The saved settings, or on and unasked when the deacon can't say. */
export async function readAnywhere(): Promise<AnywhereStatus> {
  return (await tryReadAnywhere()) ?? { enabled: true, consent: null, wake: false };
}

/** `changed` runs with the new settings when a window saves them. */
export function watchAnywhere(changed: (saved: AnywhereStatus) => void): () => void {
  const channel = new BroadcastChannel(CHANGED);
  channel.onmessage = ({ data }) => changed(data as AnywhereStatus);
  return () => channel.close();
}

/** Turns the shell's Ctrl + Alt hook on or off, now. */
export function applyAnywhere(enabled: boolean): Promise<void> {
  return invoke<void>('set_companion', { enabled }).catch(() => undefined);
}

/** Saves `params` and applies the switch when it changed. */
export async function saveAnywhere(params: {
  enabled?: boolean;
  consent?: 'allowed' | 'declined';
  wake?: boolean;
}): Promise<string | null> {
  const r = await deaconRequest('voice.anywhere_set', params);
  if (!r.ok) return r.error.message;
  const off = params.enabled === false || params.consent === 'declined';
  if (off || params.enabled === true || params.wake === true) await applyAnywhere(!off);
  const saved = await tryReadAnywhere();
  if (saved) {
    const channel = new BroadcastChannel(CHANGED);
    channel.postMessage(saved);
    channel.close();
  }
  return null;
}
