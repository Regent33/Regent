// A call has an engine of its own. What it did in a chat that is open here showed
// only after a restart (owner, 2026-12-31).
import { expect, test } from "bun:test";
import { FOLLOW_MS } from "../../../../../shared/contracts/followChat.ts";
import { chatRig, KEY } from "./chatRig.tsx";

test("what a call adds to the open chat comes in by itself, and own turns once", async () => {
  const rows = [{ id: 1, role: "user", text: "hello" }];
  const tip = () => rows.at(-1)?.id ?? 0;
  const rig = chatRig({
    "session.history": ({ after, seen }) => ({
      tip: tip(),
      rows:
        tip() <= Number(after) || tip() === seen ? null : rows.filter((r) => r.id > Number(after)),
    }),
  });
  const ticks = (n: number) => new Promise((done) => setTimeout(done, FOLLOW_MS * n + 200));
  try {
    await ticks(0);
    rows.push({ id: 2, role: "user", text: "make the wings wider" });
    rows.push({ id: 3, role: "assistant", text: "The wings are wider." });
    await ticks(1);
    const said = rig.look();
    expect(said).toContain("make the wings wider");
    expect(said).toContain("The wings are wider.");
    expect(said).not.toContain("hello");
    // Typed here: the engine's own events tell it, and the stored copy doesn't again.
    await rig.press("and the tail", KEY.enter);
    rows.push({ id: 4, role: "user", text: "and the tail" });
    rows.push({ id: 5, role: "assistant", text: "stored copy" });
    rig.say("turn.complete", { reply: "The tail too." });
    await ticks(1);
    expect(rig.look()).not.toContain("stored copy");
  } finally {
    rig.end();
  }
}, 15_000);
