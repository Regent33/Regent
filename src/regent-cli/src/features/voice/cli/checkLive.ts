import { provenToken, VOICE_ADDRESS, type VoiceRequest } from "./voiceProof.ts";
import { CALL_PROTOCOL } from "./voiceServe.ts";

const base = `http://${VOICE_ADDRESS}`;

export async function checkLive(
  profile: string,
  model: string,
  slot: number,
  request: VoiceRequest = fetch,
  readToken?: () => Promise<string>,
): Promise<string | undefined> {
  try {
    const health = await request(`${base}/health`, {
      signal: AbortSignal.timeout(1500),
      redirect: "error",
    });
    const info = (await health.json()) as { engine?: string; call_protocol?: number };
    if (
      !health.ok ||
      !info.engine?.startsWith("regent-voice-server") ||
      info.call_protocol !== CALL_PROTOCOL
    )
      return "Start the current Regent voice server.";
    const token = await provenToken(profile, request, readToken);
    if (!token) return "What answers there isn't this Regent's voice server. Restart it.";
    const params = new URLSearchParams({ model, slot: String(slot), consent: "true" });
    const response = await request(`${base}/call/live/check?${params}`, {
      method: "POST",
      headers: { "x-call-token": token },
      redirect: "error",
      signal: AbortSignal.timeout(16000),
    });
    if (response.status === 401) return "Start the voice server of this Regent.";
    const body = (await response.json()) as { connected?: boolean; model?: string; error?: string };
    if (!response.ok || !body.connected || body.model !== model)
      return body.error || "Live connection failed. Check the model and selected key.";
    return undefined;
  } catch {
    return "Voice server unavailable. Run regent voice serve and retry.";
  }
}
