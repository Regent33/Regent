// Esc and Ctrl-C in a chat. One Ctrl-C used to stop the answer AND arm the
// exit, so the habit of pressing it twice left the chat; Esc did nothing.
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

/** A chat whose answer runs until it is stopped, as the engine ends one. */
async function answering() {
  const turn = Promise.withResolvers<unknown>();
  const rig = chatRig({
    "prompt.submit": () => turn.promise,
    "turn.interrupt": () => {
      rig.say("turn.interrupted", { error: "core: interrupted" });
      turn.resolve(Error("core: interrupted"));
      return { cancelled: true };
    },
  });
  await rig.press("hello", KEY.enter);
  expect(rig.asked("prompt.submit")).toBe(1);
  rig.look();
  return rig;
}

test("Esc stops the answer, and that is said once", async () => {
  const rig = await answering();
  try {
    await rig.press(KEY.esc);
    expect(rig.asked("turn.interrupt")).toBe(1);
    await Bun.sleep(50);
    const said = rig.look();
    expect(said.match(/interrupted/g)).toHaveLength(1);
    expect(said).not.toContain("core:");
  } finally {
    rig.end();
  }
});

test("Ctrl-C stops the answer without arming the exit; an idle, empty box leaves on the second", async () => {
  const rig = await answering();
  try {
    await rig.press(KEY.ctrlC);
    expect(rig.asked("turn.interrupt")).toBe(1);
    expect(rig.look()).not.toContain("again to exit");
    await rig.press(KEY.ctrlC);
    expect(rig.look()).toContain("again to exit");
    expect(rig.left()).toBe(false);
    await rig.press(KEY.ctrlC);
    expect(rig.left()).toBe(true);
  } finally {
    rig.end();
  }
});

test("Ctrl-C leaves also when the engine never stops", async () => {
  const rig = chatRig({ "prompt.submit": () => new Promise(() => {}) });
  try {
    await rig.press("hello", KEY.enter, KEY.ctrlC);
    expect(rig.asked("turn.interrupt")).toBe(1);
    await rig.press(KEY.esc);
    expect(rig.look()).not.toContain("again to exit");
    await rig.press(KEY.ctrlC, KEY.ctrlC);
    expect(rig.left()).toBe(true);
  } finally {
    rig.end();
  }
});

test("Ctrl-C with words in the box clears the box, and only that", async () => {
  const rig = chatRig();
  try {
    await rig.press("half a thought");
    rig.look();
    await rig.press(KEY.ctrlC);
    const said = rig.look();
    expect(said).toContain("What can I do for you?");
    expect(said).not.toContain("again to exit");
    expect(rig.asked("turn.interrupt")).toBe(0);
  } finally {
    rig.end();
  }
});

test("Ctrl-C stops an answer that waits behind a question", async () => {
  const rig = await answering();
  try {
    const options = [{ id: "a", label: "Yes" }];
    const question = { id: "q", kind: "single_select", prompt: "Go on?", options };
    rig.say("question.request", { questionnaire: { id: "f", questions: [question] } });
    await Bun.sleep(60);
    await rig.press(KEY.ctrlC);
    expect(rig.asked("question.respond")).toBe(1);
    expect(rig.asked("turn.interrupt")).toBe(1);
  } finally {
    rig.end();
  }
});
