import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { CALL_PROTOCOL } from "./voiceServe.ts";

const base = "http://127.0.0.1:8000";

export async function checkLive(
  profile: string,
  model: string,
  slot: number,
  request: (url: string, options: RequestInit) => Promise<Response> = fetch,
  readToken = () => readFile(join(regentHome(profile), "voice-call.token"), "utf8"),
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
    const token = (await readToken()).trim();
    if (!token) return "Missing local voice token. Restart the voice server.";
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
