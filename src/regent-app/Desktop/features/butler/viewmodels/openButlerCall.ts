// Call-open, split from useButlerCall (file-size rule): the voice server +
// session and the microphone, started in parallel, reduced to either a
// live stream or the one message the call should show.
import { ensureVoiceServer } from '@/shared/infrastructure/voice/ensure';
import { reportCaptureFailure } from '@/shared/infrastructure/captureFailure';
import { t } from '@/shared/i18n/t';
import { beginCallSession } from '@/features/butler/data/speechClient';
import { openMic } from '@/shared/infrastructure/mic';

export type SessionStart = ReturnType<typeof beginCallSession>;

/** `message: null` means the call was closed mid-open: nothing to show. */
export type CallOpen =
  | { readonly ok: true; readonly stream: MediaStream }
  | { readonly ok: false; readonly message: string | null };

export async function openButlerCall(
  sessionStart: { current: SessionStart | null },
  isCancelled: () => boolean,
): Promise<CallOpen> {
  // Server boot and the OS media prompt are independent. Running them in
  // parallel removes their additive startup delay, especially on first use.
  const [ensured, media] = await Promise.all([
    ensureVoiceServer().then(async (result) => {
      if (!result.ok) return { result, session: undefined };
      // React StrictMode mounts the effect twice in development. Cache the
      // in-flight handshake so those effects cannot create two sessions.
      sessionStart.current ??= beginCallSession();
      const session = await sessionStart.current;
      if (!session.ok) sessionStart.current = null;
      return { result, session };
    }),
    openMic().then(
      (stream) => ({ ok: true as const, stream }),
      (error: unknown) => ({ ok: false as const, error }),
    ),
  ]);
  const stop = () => {
    if (media.ok) for (const track of media.stream.getTracks()) track.stop();
  };
  if (isCancelled()) {
    stop();
    return { ok: false, message: null };
  }
  if (!ensured.result.ok) {
    stop();
    return { ok: false, message: ensured.result.error.message };
  }
  if (!media.ok) return { ok: false, message: reportCaptureFailure('microphone', media.error) };
  if (ensured.session === undefined || !ensured.session.ok) {
    stop();
    const message =
      ensured.session?.error.kind === 'voice-session-timeout'
        ? t().butler.sessionTimeout
        : ensured.session?.error.message || t().butler.sessionFailed;
    return { ok: false, message };
  }
  return { ok: true, stream: media.stream };
}
