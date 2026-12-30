import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

const save = (id: string, session_id: string) => ({ id, session_id, content: `About ${id}` });

test("what this chat wants to keep is asked, and only a clear yes keeps it", async () => {
  let waiting = [save("w1", "s1"), save("other", "s2")];
  const rig = chatRig({
    "memory.pending": () => waiting,
    "memory.approve": ({ id }) => {
      waiting = waiting.filter((w) => w.id !== id);
      return { approved: true };
    },
  });
  await Bun.sleep(80);
  const seen = rig.look();
  expect(seen).toContain("About w1");
  expect(seen).toContain("Should he remember this?");
  expect(seen).not.toContain("About other");
  await rig.press("2");
  const approved = rig.calls.filter(([method]) => method === "memory.approve");
  expect(approved).toEqual([["memory.approve", { id: "w1" }]]);

  // An Enter meant for a message puts the next one off, and it isn't asked again.
  waiting = [save("w2", "s1")];
  rig.say("memory.waiting");
  await Bun.sleep(80);
  expect(rig.look()).toContain("About w2");
  await rig.press(KEY.enter);
  rig.look();
  rig.say("memory.waiting");
  await Bun.sleep(80);
  expect(rig.asked("memory.approve")).toBe(1);
  expect(rig.asked("memory.reject")).toBe(0);
  expect(rig.look()).not.toContain("Should he remember this?");
  rig.end();
});

test("it waits while an answer is being written", async () => {
  let waiting: ReturnType<typeof save>[] = [];
  const rig = chatRig({
    "memory.pending": () => waiting,
    "prompt.submit": () => new Promise(() => {}),
  });
  await rig.press("h", "i", KEY.enter);
  waiting = [save("w3", "s1")];
  rig.say("memory.waiting");
  await Bun.sleep(80);
  expect(rig.look()).not.toContain("About w3");
  rig.say("message.complete", { reply: "done" });
  rig.say("turn.complete");
  await Bun.sleep(80);
  expect(rig.look()).toContain("About w3");
  await rig.press("3");
  expect(rig.asked("memory.reject")).toBe(1);
  rig.end();
});
