import { isSelfEcho } from '@/features/butler/domain/selfEcho';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { callHeaders, wavBytes } from './speechClient';
import { microphoneRoute } from './microphoneRoute';

export function callerWords(heard: unknown, spoken: { reply: string; filler: string }) {
  if (typeof heard !== 'string' || !heard.trim()) return;
  if (isSelfEcho(heard, spoken.reply) || isSelfEcho(heard, spoken.filler)) return;
  return heard.trim();
}

// Verification must not touch the agent. Only a confirmed new utterance
// can supersede playback, and a permission answer stays on its own turn. On a
// live call too: this computer hears the words, not the provider.
export async function verifyInterruption(
  frames: Float32Array[], rate: number, signal: AbortSignal,
  spoken: () => { reply: string; filler: string }, answered: () => void,
): Promise<string | undefined> {
  if (signal.aborted) return;
  const url = microphoneRoute(SPEECH_URL, null, undefined, false);
  url.pathname = '/call/verify';
  const headers = await callHeaders();
  const res = await fetch(url, {
    method: 'POST', body: wavBytes(frames, rate), headers, redirect: 'error',
    signal: AbortSignal.any([signal, AbortSignal.timeout(6000)]),
  });
  if (!res.ok) return;
  const body = await res.text();
  if (signal.aborted) return;
  for (const line of body.split('\n')) {
    if (!line.trim()) continue;
    const message = JSON.parse(line);
    if (message.answered) { answered(); return; }
    if (message.heard) return callerWords(message.heard, spoken());
  }
}

/** What somebody has said so far, as this computer hears it. Null: it can't
 * tell (no recognizer here, or an older voice server). */
export async function wordsSoFar(frames: Float32Array[], rate: number): Promise<string | null> {
  const reply = await fetch(`${SPEECH_URL}/call/words`, {
    method: 'POST', body: wavBytes(frames, rate), headers: await callHeaders(), redirect: 'error',
    signal: AbortSignal.timeout(1500),
  });
  if (!reply.ok) return null;
  const { heard } = (await reply.json()) as { heard?: unknown };
  return typeof heard === 'string' ? heard : null;
}
