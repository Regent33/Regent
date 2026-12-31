// "Allow it?": "yes please" was a no, and a question vanished from the screen.
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

async function asked(...keys: string[]) {
  const rig = chatRig({ "prompt.submit": () => new Promise(() => {}) });
  await rig.press("tidy up", KEY.enter);
  rig.say("tool.start", { tool: "terminal", args_summary: '{"command":"rm -rf old_things"}' });
  rig.say("approval.request", { tool: "terminal", action: "rm -rf old_things" });
  await Bun.sleep(60);
  const card = rig.look();
  await rig.press(...keys);
  rig.say("tool.complete", { tool: "terminal", is_error: true });
  await Bun.sleep(60);
  const sent = rig.calls.find(([method]) => method === "approval.respond")?.[1];
  const said = rig.look();
  rig.end();
  return { card, sent, said };
}

test.each(["y", "yes please", "OK", "Sure!", "go ahead"])("%s is a yes", async (words) => {
  const { sent, said } = await asked(words, KEY.enter);
  expect(sent).toMatchObject({ approved: true });
  expect(said).toContain("✗ Run a command");
});

test("a no is a no, and nothing went wrong", async () => {
  const { sent, said } = await asked("no", KEY.enter);
  expect(sent).toEqual({ session_id: "s1", approved: false });
  expect(said).toContain("you said no");
  expect(said).not.toContain("✗ Run a command");
});

test("other words are a no that says why, and stay on the screen", async () => {
  const { sent, said } = await asked("yes, but not the photos", KEY.enter);
  expect(sent).toMatchObject({ approved: false, feedback: "yes, but not the photos" });
  expect(said.split("yes, but not the photos").length).toBeGreaterThan(2);
});

test("the card says what he wants to do, and Enter alone is a no", async () => {
  const { card, sent } = await asked(KEY.enter);
  expect(card).toContain("Regent asks first");
  expect(card).toContain("rm -rf old_things");
  expect(sent).toEqual({ session_id: "s1", approved: false });
});

test("the arrows choose, and a no can say why", async () => {
  expect((await asked(KEY.left, KEY.enter)).sent).toMatchObject({ approved: true });
  expect((await asked(KEY.right, KEY.left, KEY.enter)).sent).toMatchObject({ approved: false });
  const why = await asked(KEY.right, KEY.enter, "keep them", KEY.enter);
  expect(why.sent).toMatchObject({ approved: false, feedback: "keep them" });
});

test("a long program stands whole in the chat, never cut off", async () => {
  const rig = chatRig({ "prompt.submit": () => new Promise(() => {}) });
  try {
    await rig.press("build it", KEY.enter);
    const code = Array.from({ length: 30 }, (_, i) => `step(${i})`).join("\n");
    rig.say("approval.request", { tool: "code", action: `run: ${JSON.stringify({ code })}` });
    await Bun.sleep(60);
    const said = rig.look();
    expect(said).toContain("step(0)");
    expect(said).toContain("step(29)");
    expect(said).toContain("The whole text stands above");
  } finally {
    rig.end();
  }
});
