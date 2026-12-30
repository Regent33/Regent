// Voice-server lifecycle seam: probe :8000/health, spawn via the Rust
// `voice_spawn` command when down, poll until it answers. Mirrors `regent
// call`'s reuse semantics — an already-running server is used as-is (with the
// documented stale-binary caveat).
import { invoke } from '@tauri-apps/api/core';
import { type Failure, type Result, err, failure, ok } from '@/shared/kernel/result';
import { t } from '@/shared/i18n/t';
import { isTauri } from '@/shared/infrastructure/rpc/client';
import {
  isCompatibleVoiceHealth,
  voiceLanguageHint,
} from '@/shared/infrastructure/voice/protocol';
import { watchOpenMics } from '@/shared/infrastructure/voice/openMics';
import { voicePrewarm } from '@/shared/infrastructure/voice/prewarm';
import { NotRegentsVoice, SPEECH_URL, voiceToken } from '@/shared/infrastructure/voice/token';

export { SPEECH_URL };

const PROBE_TIMEOUT_MS = 800;
const BOOT_POLL_MS = 500;
const BOOT_DEADLINE_MS = 30_000;

/** `other`: a program that isn't Regent's voice server has its place. */
type Probe = 'current' | 'stale' | 'other' | 'down';
let ensureInFlight: Promise<Result<void, Failure>> | null = null;

async function probe(): Promise<Probe> {
  try {
    const res = await fetch(`${SPEECH_URL}/health`, {
      signal: AbortSignal.timeout(PROBE_TIMEOUT_MS),
    });
    if (!res.ok) return 'down';
    if (!isCompatibleVoiceHealth(await res.json())) return 'stale';
    if (isTauri()) await voiceToken();
    return 'current';
  } catch (cause) {
    return cause instanceof NotRegentsVoice ? 'other' : 'down';
  }
}

/** Make sure a voice server is answering on :8000, spawning one if needed, and
 * — at a real call start — turn off Windows comms-ducking first. */
export function ensureVoiceServer(): Promise<Result<void, Failure>> {
  // Best-effort, before the mic opens: stop Windows from ducking every other
  // app's audio for the duration of the call (Sound → Communications policy).
  if (isTauri()) void invoke('call_ducking_off').catch(() => undefined);
  return bringUp();
}

/** The voice server at app launch, its models asleep unless picked otherwise
 * (`voicePrewarm`). Same probe-and-spawn as ensureVoiceServer, but WITHOUT the
 * ducking registry write — that global Windows preference belongs to real voice
 * use, not app launch. */
export function startVoiceServer(): Promise<Result<void, Failure>> {
  return bringUp();
}

/** For a setting the voice server reads only when it starts (the size of the
 * speech model): a running server makes way for a fresh one, unless somebody is
 * in a call. That call keeps what it has, and the next server takes the change. */
export async function renewVoiceServer(): Promise<void> {
  if (!isTauri() || (await probe()) === 'down') return;
  const mics = watchOpenMics(() => undefined);
  const talking = await mics.any();
  mics.stop();
  if (!talking) await invoke('voice_restart', { language: spokenHere(), prewarm: voicePrewarm() }).catch(() => undefined);
}

const spokenHere = () =>
  voiceLanguageHint(typeof navigator === 'undefined' ? undefined : navigator.language);

/** Whether the running voice server can hear "Hey Regent": `loading` while its
 * models are, `old` when it is from before this existed. */
export async function wakeSupport(): Promise<'ready' | 'loading' | 'old' | 'down'> {
  try {
    const res = await fetch(`${SPEECH_URL}/health`, { signal: AbortSignal.timeout(2000) });
    const health = (await res.json()) as { wake?: boolean; warm?: boolean };
    if (health.wake !== true) return 'old';
    return health.warm === true ? 'ready' : 'loading';
  } catch {
    return 'down';
  }
}

/** Collapse concurrent React effects / mic clients into one probe-and-spawn.
 * Without this, two first-use callers can start two processes that both load
 * the large ONNX models before either one has bound port 8000. */
function bringUp(): Promise<Result<void, Failure>> {
  if (ensureInFlight) return ensureInFlight;
  ensureInFlight = bringUpOnce().finally(() => {
    ensureInFlight = null;
  });
  return ensureInFlight;
}

async function bringUpOnce(): Promise<Result<void, Failure>> {
  const state = await probe();
  if (state === 'current') return ok(undefined);
  if (state === 'other') return err(failure('voice-other', new NotRegentsVoice().message));
  if (!isTauri()) {
    return err(
      failure(
        'no-shell',
        state === 'stale'
          ? 'voice server is stale and only the desktop shell can replace it'
          : 'voice server is down and only the desktop shell can start it',
      ),
    );
  }
  try {
    await invoke(state === 'stale' ? 'voice_restart' : 'voice_spawn', { language: spokenHere(), prewarm: voicePrewarm() });
  } catch (cause) {
    return err(failure('voice-spawn', String(cause), cause));
  }
  const deadline = Date.now() + BOOT_DEADLINE_MS;
  while (Date.now() < deadline) {
    await new Promise((r) => setTimeout(r, BOOT_POLL_MS));
    const now = await probe();
    if (now === 'current') return ok(undefined);
    // The one on this computer is from another version, and so is what a
    // restart brought up. Waiting longer won't change that.
    if (now === 'other') return err(failure('voice-other', new NotRegentsVoice().message));
    if (now === 'stale') return err(failure('voice-old', t().shell.status.voiceOldWhy));
  }
  return err(failure('voice-boot', 'voice server did not come up within 30s'));
}
