// `/resume`: earlier chats could only be opened from outside, by a 36-letter id.
import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

const chat = (session_id: string, title: string) => ({
  session_id,
  title,
  source: "cli",
  model: "m1",
  message_count: 2,
  started_at: 1_000_000,
});
const CHATS = [chat("s1", "This one"), chat("s2", "Menu"), chat("s3", "Trip to Cebu")];
const LIST = { "session.list": () => CHATS };

test("/resume shows the other chats, and Enter opens the one that is picked", async () => {
  const opened: string[] = [];
  const rig = chatRig(LIST, (id) => opened.push(id));
  try {
    await rig.press("/resume", KEY.enter);
    const said = rig.look();
    expect(said).toContain("Which chat?");
    expect(said).toContain("Trip to Cebu");
    expect(said).not.toContain("This one");
    await rig.press(KEY.down, KEY.enter);
    expect(opened).toEqual(["s3"]);
    expect(rig.asked("prompt.submit")).toBe(0);
  } finally {
    rig.end();
  }
});

test("/resume with a title opens it; Esc on the list stays here", async () => {
  const opened: string[] = [];
  const rig = chatRig(LIST, (id) => opened.push(id));
  try {
    await rig.press("/resume menu", KEY.enter);
    expect(opened).toEqual(["s2"]);
    await rig.press("/resume nothing like it", KEY.enter);
    expect(rig.look()).toContain('there is no other chat "nothing like it"');
    await rig.press("/resume", KEY.enter, KEY.esc);
    await rig.press("hi", KEY.enter);
    expect(opened).toEqual(["s2"]);
    expect(rig.asked("prompt.submit")).toBe(1);
  } finally {
    rig.end();
  }
});
