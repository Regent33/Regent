// The voice server's call token, once the server has shown that it is Regent's
// own. A command in the sandbox can hold the port and answer /health like it
// (blind audit 2026-12-28), but it can't read the token's file, so it can't
// answer /prove. The same sum as the server's `domain/proof.rs`.
import { createHash, randomBytes } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";

/** By number: `localhost` may be `[::1]` too, where another program can listen. */
export const VOICE_ADDRESS = "127.0.0.1:8000";

export type VoiceRequest = (url: string, options: RequestInit) => Promise<Response>;

export function voiceProof(address: string, nonce: string, token: string): string {
  const said = `regent-voice-server ${address} ${nonce} ${token}`;
  return createHash("sha256").update(said).digest("hex");
}

/** "" when there is no token, or when who answers there doesn't know it: another
 * program, or the voice server of a separate Regent. */
export async function provenToken(
  profile: string,
  request: VoiceRequest = fetch,
  read = () => readFile(join(regentHome(profile), "voice-call.token"), "utf8"),
): Promise<string> {
  const token = (await read().catch(() => "")).trim();
  if (!token) return "";
  const nonce = randomBytes(16).toString("hex");
  try {
    const answer = await request(`http://${VOICE_ADDRESS}/prove?nonce=${nonce}`, {
      redirect: "error",
      signal: AbortSignal.timeout(3000),
    });
    return (await answer.text()) === voiceProof(VOICE_ADDRESS, nonce, token) ? token : "";
  } catch {
    return "";
  }
}
