// Why a getUserMedia call failed, as something a person can act on. Every
// caller used to read any failure as "denied" and open the mic privacy page,
// so an unplugged headset or a mic held by another app sent the user to flip
// a switch that was already on. The shell now grants Regent's own UI mic and
// camera (src-tauri/src/media_permissions.rs), so on Windows a "blocked" is the
// OS privacy layer and its settings page is the real fix; nothing else is.
import { t } from '@/shared/i18n/t';

export type MediaKind = 'microphone' | 'camera';
export type MediaFailure = 'blocked' | 'missing' | 'busy' | 'other';

/** Classifies a getUserMedia rejection by its DOMException name. */
export function mediaFailure(error: unknown): MediaFailure {
  const name =
    typeof error === 'object' && error !== null && 'name' in error ? String(error.name) : '';
  switch (name) {
    case 'NotAllowedError':
    case 'SecurityError':
      return 'blocked';
    case 'NotFoundError':
    case 'OverconstrainedError':
      return 'missing';
    case 'NotReadableError':
    case 'AbortError':
      return 'busy';
    default:
      return 'other';
  }
}

/** The open-but-silent microphone message (see deadInput.ts). */
export function silentMicMessage(label: string): string {
  return t().media.microphone.silent.replace('{device}', label);
}

export function mediaFailureMessage(kind: MediaKind, failure: MediaFailure): string {
  const m = t().media[kind];
  return m[failure];
}
