import { expect, test } from "bun:test";
import { liveRequest } from "./liveVoice.ts";

test("cloud activation is explicit, slot-specific and never accepts a raw key", () => {
  expect(liveRequest(["set", "gemini-live-1"])).toBeUndefined();
  expect(liveRequest(["set", "gemini-live-1", "--allow-cloud", "--key", "secret"])).toBeUndefined();
  expect(liveRequest(["set", "gemini-live-1", "--allow-cloud=false"])).toBeUndefined();
  expect(liveRequest(["set", "gemini-live-1", "--allow-cloud", "--slot", "9"])).toBeUndefined();
  expect(liveRequest(["set", "gemini-live-1", "--slot", "2", "--allow-cloud"])).toEqual({
    model: "gemini-live-1",
    consent: true,
    slot: 2,
    workspace: "",
  });
  expect(liveRequest(["off"])).toEqual({ model: "off" });
});

test("the one on this computer takes its address and nothing to agree to", () => {
  const at = "ws://127.0.0.1:8080/v1/realtime?model=my-voice";
  expect(liveRequest(["set", "local", "--address", at])).toEqual({
    model: "local",
    workspace: at,
  });
  expect(liveRequest(["set", "local"])).toBeUndefined();
  expect(liveRequest(["set", "local", "--allow-cloud"])).toBeUndefined();
  expect(liveRequest(["set", "gemini-live-1", "--address", at])).toBeUndefined();
});

import { checkLive } from "./checkLive.ts";
import { voiceProof } from "./voiceProof.ts";
import { CALL_PROTOCOL } from "./voiceServe.ts";

test("test connection checks the local server before reading a token and sends no audio", async () => {
  let read = 0;
  const token = async () => {
    read++;
    return "fixture";
  };
  const wrong = async () => Response.json({ engine: "other", call_protocol: CALL_PROTOCOL });
  expect(await checkLive("", "gemini-live-1", 1, wrong, token)).toBeTruthy();
  expect(read).toBe(0);
  const seen: string[] = [];
  const request = async (url: string, options?: RequestInit) => {
    seen.push(url);
    expect(options?.redirect).toBe("error");
    if (url.endsWith("/health"))
      return Response.json({ engine: "regent-voice-server", call_protocol: CALL_PROTOCOL });
    expect(options?.body).toBeUndefined();
    const nonce = new URL(url).searchParams.get("nonce");
    if (nonce) return new Response(voiceProof("127.0.0.1:8000", nonce, "fixture"));
    expect(new Headers(options?.headers).get("x-call-token")).toBe("fixture");
    return Response.json({ connected: true, model: "gemini-live-1" });
  };
  expect(await checkLive("", "gemini-live-1", 2, request, token)).toBeUndefined();
  expect(seen.at(-1)).toBe(
    "http://127.0.0.1:8000/call/live/check?model=gemini-live-1&slot=2&consent=true",
  );
  expect(read).toBe(1);
});
