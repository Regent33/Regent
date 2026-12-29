import { expect, test } from "bun:test";
import { provenToken, voiceProof } from "./voiceProof.ts";

const token = async () => "made-up-token\n";

test("the sum is the one in the voice server's own test", () => {
  const nonce = "000102030405060708090a0b0c0d0e0f";
  expect(voiceProof("127.0.0.1:8000", nonce, "made-up-token")).toBe(
    "7424f858d4901179dbe88786c7d2333d50f5c534d7f4033c296285570ef7c37f",
  );
});

test("the token goes only to the server that knows it", async () => {
  const asked: string[] = [];
  const server = (known: string) => async (url: string) => {
    asked.push(url);
    const nonce = new URL(url).searchParams.get("nonce") ?? "";
    return new Response(voiceProof("127.0.0.1:8000", nonce, known));
  };
  expect(await provenToken("", server("made-up-token"), token)).toBe("made-up-token");
  expect(await provenToken("", server("a guess"), token)).toBe("");
  const echo = async (url: string) => new Response(url);
  expect(await provenToken("", echo, token)).toBe("");
  expect(await provenToken("", server(""), async () => "")).toBe("");
  // A new question each time, and never the token in it.
  expect(new Set(asked).size).toBe(asked.length);
  expect(asked.join()).not.toContain("made-up-token");
});
