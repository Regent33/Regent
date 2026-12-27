import { expect, test } from "bun:test";
import { chatRig, KEY } from "./chatRig.tsx";

test("@ lists files; Enter takes one, and the next Enter sends it", async () => {
  const rig = chatRig();
  try {
    await rig.press("look at @package.j");
    expect(rig.look()).toContain("@package.json");
    await rig.press(KEY.enter);
    expect(rig.asked("prompt.submit")).toBe(0);
    await rig.press(KEY.enter);
    await Bun.sleep(60);
    const sent = rig.calls.find(([method]) => method === "prompt.submit")?.[1];
    expect(String(sent?.text)).toContain("look at @file:package.json");
    expect(String(sent?.text)).toContain('"ink"'); // what the file says
  } finally {
    rig.end();
  }
});

test("Esc closes the list, and the words go as they are", async () => {
  const rig = chatRig();
  try {
    await rig.press("ask @package", KEY.esc, KEY.enter);
    const sent = rig.calls.find(([method]) => method === "prompt.submit")?.[1];
    expect(sent?.text).toBe("ask @package");
  } finally {
    rig.end();
  }
});
