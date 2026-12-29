import { expect, test } from "bun:test";
import { callCommand, describeAnywhere, describeWake } from "./callCommand.ts";
import { describeKeys } from "./callListenCommand.ts";
import { describeCallVoice } from "./callVoiceCommand.ts";

const providers = [
  {
    id: "kokoro",
    label: "Kokoro (on this computer)",
    models: ["kokoro-en-v0_19"],
    key_var: null,
    has_key: true,
  },
  {
    id: "cartesia",
    label: "Cartesia",
    models: ["sonic-3.6"],
    key_var: "CARTESIA_API_KEY",
    has_key: false,
  },
];

test("the call voice reads as one line, flagging a missing key or voice", () => {
  expect(describeCallVoice({ provider: "kokoro", voice: "", model: "", providers })).toBe(
    "Kokoro (on this computer)",
  );
  expect(describeCallVoice({ provider: "cartesia", voice: "", model: "", providers })).toBe(
    "Cartesia · no voice picked yet · sonic-3.6 · no key (CARTESIA_API_KEY)",
  );
});

test("a voice its maker switches off says when", () => {
  const going = {
    id: "openai",
    label: "OpenAI",
    models: ["gpt-realtime-tts"],
    key_var: "OPENAI_API_KEY",
    has_key: true,
    ends: "2027-01-06",
  };
  expect(
    describeCallVoice({ provider: "openai", voice: "onyx", model: "", providers: [going] }),
  ).toBe("OpenAI · onyx · gpt-realtime-tts · OpenAI switches it off on 2027-01-06");
});

const fish = {
  id: "fish",
  label: "Fish Audio",
  models: ["s2.1-pro"],
  key_var: "FISH_API_KEY",
  has_key: true,
  keys: [
    { slot: 1, masked: "****aaaa" },
    { slot: 3, masked: "****cccc" },
  ],
};

test("several keys name the one speaking and whether it switches", () => {
  const v = { provider: "fish", voice: "v1", model: "", providers: [fish] };
  expect(describeCallVoice({ ...v, key: 3 })).toBe(
    "Fish Audio · v1 · s2.1-pro · key 3, switches when it fails",
  );
  // An empty chosen slot speaks with the first key there is.
  expect(describeCallVoice({ ...v, key: 2, switch: false })).toBe(
    "Fish Audio · v1 · s2.1-pro · key 1",
  );
});

test("voice keys lists the slots masked and marks the one in use", () => {
  const lines = describeKeys(
    "fish",
    { provider: "fish", model: "", key: 3, providers: [fish] },
    {
      provider: "fish",
      model: "",
      key: 1,
      providers: [fish],
    },
  );
  expect(lines).toEqual([
    "  1  FISH_API_KEY             ****aaaa  ← input",
    "  3  FISH_API_KEY_3           ****cccc  ← voice",
  ]);
  expect(describeKeys("kokoro", { provider: "kokoro", model: "", providers })).toContain(
    "has no keys",
  );
});

test("Hey Regent is off unless it and Regent anywhere are on, and saves only its own switch", async () => {
  const on = { enabled: true, consent: "allowed", wake: true } as const;
  expect(describeWake({ enabled: true, consent: "allowed" })).toBe("off"); // an older engine
  expect(describeWake({ ...on, enabled: false })).toBe("off");
  expect(describeWake(on)).toContain("microphone stays open");
  const sent: unknown[] = [];
  const client = {
    call: async (method: string, params: unknown) => {
      sent.push([method, params]);
      return { ok: true, value: on };
    },
  } as unknown as Parameters<typeof callCommand>[0];
  expect(await callCommand(client, "wake", ["on"])).toBe(0);
  expect(sent[0]).toEqual(["voice.anywhere_set", { wake: true }]);
  expect(await callCommand(client, "wake", ["maybe"])).not.toBe(0);
  expect(sent).toHaveLength(2);
});

test("Regent anywhere reads as on, off, or still to ask", () => {
  expect(describeAnywhere({ enabled: false, consent: "allowed" })).toBe("off");
  expect(describeAnywhere({ enabled: true, consent: "allowed" })).toBe("on");
  expect(describeAnywhere({ enabled: true, consent: null })).toContain("asks the first time");
});
