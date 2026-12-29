// Regent anywhere's look-ahead: ask the agent to read the screen the moment
// Ctrl + Alt goes down, so the question's turn already has it (W1 step 2).
// Best effort: a look that fails only means the turn looks for itself.
import { beginCallSession, callHeaders, forgetCallToken } from '@/features/butler/data/speechClient';
import { SPEECH_URL, ensureVoiceServer } from '@/shared/infrastructure/voice/ensure';

let engine: Promise<boolean> | null = null;

/** Share one startup per popup. A failure can be retried on the next hold. */
export function openEngine(): Promise<boolean> {
  if (engine) return engine;
  const opening: Promise<boolean> = ensureVoiceServer()
    .then(async (up) => engine === opening && up.ok && (await beginCallSession()).ok)
    .catch(() => false)
    .then((ok) => {
      if (!ok && engine === opening) engine = null;
      return ok;
    });
  engine = opening;
  return opening;
}

/** The voice server can restart between popups and issue a new token. */
export function endEngineSession(): void {
  engine = null;
  forgetCallToken();
}

type Look = { x: number; y: number; width: number; height: number };

export async function postLook(look: Look): Promise<void> {
  await fetch(`${SPEECH_URL}/call/look`, {
    method: 'POST',
    headers: await callHeaders({ 'content-type': 'application/json' }),
    body: JSON.stringify(look),
  }).catch(() => undefined);
}
