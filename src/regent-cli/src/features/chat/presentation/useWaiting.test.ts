// A message sent while Regent works: it waits or it interrupts, and after a stop
// it never leaves by itself (2026-12-30).
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

const sent = (rig: ReturnType<typeof chatRig>) =>
  rig.calls.filter(([method]) => method === "prompt.submit").map(([, p]) => p.text);

/** An answer runs until it is stopped or `done`. */
async function working(chat: Record<string, unknown> = {}) {
  let end = (_: unknown) => {};
  const rig = chatRig({
    "config.get": () => ({ chat }),
    "prompt.submit": () => new Promise((resolve) => (end = resolve)),
    "turn.interrupt": () => {
      rig.say("turn.interrupted", {});
      end(Error("core: interrupted"));
      return { cancelled: true };
    },
  });
  await rig.press("build it", KEY.enter);
  rig.say("turn.started");
  const done = async () => {
    rig.say("message.complete", { reply: "built" });
    rig.say("turn.complete");
    end({});
    await Bun.sleep(60);
  };
  return { rig, done };
}

test("it waits, and goes out when the answer is there", async () => {
  const { rig, done } = await working();
  try {
    await rig.press("then the menu", KEY.enter);
    expect(sent(rig)).toEqual(["build it"]);
    await done();
    expect(sent(rig)).toEqual(["build it", "then the menu"]);
  } finally {
    rig.end();
  }
});

test("after a stop it stands in the box again and is not sent", async () => {
  const { rig } = await working();
  try {
    await rig.press("then the menu", KEY.enter);
    rig.look();
    await rig.press(KEY.esc);
    await Bun.sleep(80);
    expect(sent(rig)).toEqual(["build it"]);
    expect(rig.look()).toContain("back in the box");
    await rig.press(KEY.enter);
    expect(sent(rig)).toEqual(["build it", "then the menu"]);
  } finally {
    rig.end();
  }
});

test("chosen so, it stops the answer and is taken instead; /queue still waits", async () => {
  const { rig, done } = await working({ while_busy: "interrupt" });
  try {
    await rig.press("/queue and this after", KEY.enter);
    expect(rig.asked("turn.interrupt")).toBe(0);
    await rig.press("no, the menu", KEY.enter);
    await Bun.sleep(60);
    expect(rig.asked("turn.interrupt")).toBe(1);
    expect(sent(rig)).toEqual(["build it", "no, the menu"]);
    rig.say("turn.started");
    await done();
    expect(sent(rig)).toEqual(["build it", "no, the menu", "and this after"]);
  } finally {
    rig.end();
  }
});

test("/queue off is the setting both apps share", async () => {
  const rig = chatRig();
  try {
    await rig.press("/queue off", KEY.enter);
    await Bun.sleep(40);
    const set = rig.calls.find(([method]) => method === "config.set");
    expect(set?.[1]).toEqual({ path: "chat.while_busy", value: "interrupt" });
    expect(rig.look()).toContain("stops the answer");
  } finally {
    rig.end();
  }
});
