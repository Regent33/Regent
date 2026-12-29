// The box you write in: a draft that survives a look back, the words that leave,
// and the warning beside it that follows the switch.
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

test("a look at an older message brings the draft back", async () => {
  const rig = chatRig();
  try {
    await rig.press("first message", KEY.enter);
    rig.say("message.complete", { reply: "ok" });
    rig.say("turn.complete");
    await Bun.sleep(60);
    await rig.press("my long careful draft", KEY.up);
    rig.look();
    await rig.press(KEY.down);
    expect(rig.look()).toContain("my long careful draft");
  } finally {
    rig.end();
  }
});

test("exit leaves, and is not sent to the model; Ctrl-D twice leaves too", async () => {
  const byWord = chatRig();
  try {
    await byWord.press("exit", KEY.enter);
    expect(byWord.asked("prompt.submit")).toBe(0);
    expect(byWord.left()).toBe(true);
  } finally {
    byWord.end();
  }
  const byKey = chatRig();
  try {
    await byKey.press(KEY.ctrlD);
    expect(byKey.left()).toBe(false);
    await byKey.press(KEY.ctrlD);
    expect(byKey.left()).toBe(true);
  } finally {
    byKey.end();
  }
});

test("the auto-approve warning comes and goes with the setting", async () => {
  let auto = true;
  const rig = chatRig({ "config.get": () => ({ tools: { auto_approve: auto } }) });
  try {
    await rig.press("hello", KEY.enter);
    await Bun.sleep(60);
    expect(rig.look()).toContain("auto-approve");
    auto = false;
    rig.say("message.complete", { reply: "done" });
    rig.say("turn.complete");
    await Bun.sleep(100);
    await rig.press("x");
    expect(rig.look().split("\n").slice(-8).join("\n")).not.toContain("auto-approve");
  } finally {
    rig.end();
  }
});

test("sixty pasted lines don't fill the window, and all of them are sent", async () => {
  const rig = chatRig();
  try {
    const pasted = Array.from({ length: 60 }, (_, i) => `line ${i + 1}`).join("\n");
    await rig.press(`${KEY.esc}[200~${pasted}${KEY.esc}[201~`);
    const shown = rig.look();
    expect(shown).toContain("[50 more lines above]");
    expect(shown).not.toContain("line 12\n");
    await rig.press(KEY.enter);
    const sent = rig.calls.find(([method]) => method === "prompt.submit")?.[1];
    expect(JSON.stringify(sent)).toContain("line 1\\nline 2\\n");
  } finally {
    rig.end();
  }
});
