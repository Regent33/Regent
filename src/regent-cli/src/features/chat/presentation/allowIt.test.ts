// "Allow it?": "yes please" was a no, and a question vanished from the screen.
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

async function asked(words: string) {
  const rig = chatRig({ "prompt.submit": () => new Promise(() => {}) });
  await rig.press("tidy up", KEY.enter);
  rig.say("approval.request", { tool: "terminal", action: "rm -rf old_things" });
  await Bun.sleep(60);
  rig.look();
  await rig.press(words, KEY.enter);
  rig.say("tool.complete", { tool: "terminal", is_error: true });
  await Bun.sleep(60);
  const sent = rig.calls.find(([method]) => method === "approval.respond")?.[1];
  const said = rig.look();
  rig.end();
  return { sent, said };
}

test.each(["y", "yes please", "OK", "Sure!", "go ahead"])("%s is a yes", async (words) => {
  const { sent, said } = await asked(words);
  expect(sent).toMatchObject({ approved: true });
  expect(said).toContain("Run a command: that didn't work");
});

test("a no is a no, and nothing went wrong", async () => {
  const { sent, said } = await asked("no");
  expect(sent).toEqual({ session_id: "s1", approved: false });
  expect(said).toContain("you said no");
  expect(said).not.toContain("didn't work");
});

test("other words are a no that says why, and stay on the screen", async () => {
  const { sent, said } = await asked("yes, but not the photos");
  expect(sent).toMatchObject({ approved: false, feedback: "yes, but not the photos" });
  expect(said.split("yes, but not the photos").length).toBeGreaterThan(2);
});
