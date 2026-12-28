import { invoke } from '@tauri-apps/api/core';
import { t } from '@/shared/i18n/t';
import { startVoiceServer, SPEECH_URL } from '@/shared/infrastructure/voice/ensure';

export async function checkLive(model: string, slot: number): Promise<string | undefined> {
  try {
    const up = await startVoiceServer();
    if (!up.ok) return up.error.message;
    const token = await invoke<string>('voice_call_token');
    const url = new URL('/call/live/check', SPEECH_URL);
    url.search = new URLSearchParams({ model, slot: String(slot), consent: 'true' }).toString();
    const response = await fetch(url, {
      method: 'POST', headers: { 'x-call-token': token }, redirect: 'error',
      signal: AbortSignal.timeout(16000),
    });
    const reply = (await response.json()) as { connected?: boolean; model?: string; error?: string };
    if (response.ok && reply.connected && reply.model === model) return undefined;
    return reply.error || t().settings.liveVoice.testFailed;
  } catch {
    return t().settings.liveVoice.testNoServer;
  }
}
