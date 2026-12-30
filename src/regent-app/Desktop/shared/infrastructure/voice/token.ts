// The voice server's call token, once the server has shown that it is Regent's
// own. A command in the sandbox can hold the port and answer /health like it
// (blind audit 2026-12-28), and would then hear the token and the microphone.
// It can't read the token's file, so it can't answer /prove; the shell checks
// the answer and hands the token out only then. Nothing else in the App asks
// the shell for it, and nothing goes to the server without it.
import { invoke } from '@tauri-apps/api/core';
import { t } from '@/shared/i18n/t';

/** By number: `localhost` may be `[::1]` too, where another program can listen
 * while Regent's own server has this one. */
export const SPEECH_URL = import.meta.env.VITE_SPEECH_URL || 'http://127.0.0.1:8000';

/** Another program answers where Regent's voice server should. */
export class NotRegentsVoice extends Error {
  constructor() {
    super(t().shell.status.voiceOther);
    this.name = 'NotRegentsVoice';
  }
}

type Ask = (address: string, nonce: string, proof: string) => Promise<string>;
const askShell: Ask = (address, nonce, proof) => invoke<string>('voice_call_token', { address, nonce, proof });

export async function voiceToken(ask: Ask = askShell, fetcher: typeof fetch = fetch): Promise<string> {
  const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, '0')).join('');
  const answer = await fetcher(`${SPEECH_URL}/prove?nonce=${nonce}`, {
    redirect: 'error', cache: 'no-store', signal: AbortSignal.timeout(3000),
  });
  // Whatever it says: the shell knows the one right answer.
  const proof = (await answer.text()).slice(0, 100);
  try {
    return await ask(new URL(SPEECH_URL).host, nonce, proof);
  } catch (cause) {
    if (String(cause).includes('voice-not-proven')) throw new NotRegentsVoice();
    throw cause;
  }
}
