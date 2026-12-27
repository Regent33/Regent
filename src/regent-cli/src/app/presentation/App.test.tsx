// `/new` only cleared the screen: the old conversation still went to the model.
import { expect, test } from "bun:test";
import { App } from "@app/presentation/App.tsx";
import { KEY, rigOf } from "@features/chat/presentation/chatRig.tsx";

test("/new opens another chat, as often as it is asked, and says so", async () => {
  let made = 0;
  const answers = {
    "session.create": () => ({ session_id: `s${++made}` }),
    "model.get": () => ({ model: "mine/m1" }),
  };
  const rig = rigOf(answers, (client) => (
    <App client={client} resumeSessionId={undefined} home="." />
  ));
  const last = () => rig.calls.findLast(([method]) => method === "prompt.submit")?.[1];
  try {
    await Bun.sleep(60);
    await rig.press("my dog is Rex", KEY.enter);
    expect(last()).toMatchObject({ session_id: "s1" });
    rig.look();
    await rig.press("/new", KEY.enter);
    expect(rig.look()).toContain("new chat");
    // The answer of the chat they left is stopped, not left running unseen.
    expect(rig.asked("turn.interrupt")).toBe(1);
    await rig.press("what is my dog called", KEY.enter);
    expect(last()).toMatchObject({ session_id: "s2" });
    await rig.press("/clear", KEY.enter);
    await rig.press("hi", KEY.enter);
    expect(last()).toMatchObject({ session_id: "s3" });
  } finally {
    rig.end();
  }
});

test("a chat that can't be opened says why and ends, with nothing left to press", async () => {
  let failed = false;
  const answers = { "session.resume": () => Error("unknown session nope") };
  const rig = rigOf(answers, (client) => (
    <App
      client={client}
      resumeSessionId="nope"
      home="."
      onFail={() => {
        failed = true;
      }}
    />
  ));
  try {
    await Bun.sleep(120);
    expect(rig.look()).toContain("nope");
    expect(failed).toBe(true);
    expect(rig.left()).toBe(true);
  } finally {
    rig.end();
  }
});
