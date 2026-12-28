import { expect, test } from "bun:test";
import { type CallListen, describeListen } from "./callListenCommand.ts";

const local = { id: "whisper", label: "On this computer", models: ["auto", "whisper"] };
const listen = (model: string): CallListen =>
  ({
    provider: "whisper",
    model,
    providers: [{ ...local, key_var: null, has_key: true }],
  }) as CallListen;

test("names what listens on this computer", () => {
  const auto = "On this computer · Parakeet for English, Whisper for the rest";
  expect(describeListen(listen("auto"))).toBe(auto);
  expect(describeListen(listen(""))).toBe(auto);
  expect(describeListen(listen("whisper"))).toBe("On this computer · Whisper only");
});
