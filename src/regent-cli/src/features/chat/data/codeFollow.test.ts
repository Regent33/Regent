// The terminal showed nothing of what a coding session did (2026-12-30).
import { expect, test } from "bun:test";
import { chatRig, KEY } from "../presentation/chatRig.tsx";

test("the steps and the code of this chat's coding session are shown, and nobody else's", async () => {
  const rig = chatRig({ "prompt.submit": () => new Promise(() => {}) });
  try {
    await rig.press("fold it", KEY.enter);
    const child = (id: string, path: string) =>
      rig.say("tool.start", {
        session_id: id,
        tool: "write_file",
        args_detail: { kind: "write", path, after: "const FEW = 3;\n" },
      });
    const done = (id: string) => rig.say("tool.complete", { session_id: id, tool: "write_file" });
    rig.say("code.started", { session_id: "other" });
    child("other", "theirs.ts");
    rig.say("tool.start", { tool: "code_task" });
    rig.say("code.started", { session_id: "mine" });
    child("mine", "fold.ts");
    done("mine");
    done("other");
    rig.say("code.checking", { session_id: "tester" });
    rig.say("tool.start", { session_id: "tester", tool: "try_page", args_summary: "{}" });
    rig.say("tool.complete", { session_id: "tester", tool: "try_page" });
    rig.say("code.verify", { session_id: "mine", passed: true, summary: "12 passed" });
    await Bun.sleep(80);
    const seen = rig.look();
    expect(seen).toContain("fold.ts +1");
    expect(seen).toContain("+ const FEW = 3;");
    expect(seen).toContain("the tests pass: 12 passed");
    expect(seen).toContain("tries it out");
    expect(seen).toContain("Try the page");
    expect(seen).not.toContain("theirs.ts");
    rig.say("tool.complete", { tool: "code_task" });
    child("mine", "late.ts");
    await Bun.sleep(40);
    expect(rig.look()).not.toContain("late.ts");
  } finally {
    rig.end();
  }
});
