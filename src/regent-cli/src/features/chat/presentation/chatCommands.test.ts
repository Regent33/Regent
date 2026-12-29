import { expect, test } from "bun:test";
import { SLASH_COMMANDS } from "@app/config/commands.ts";
import { type ChatCommandContext, runCommand } from "@features/chat/presentation/chatCommands.ts";

function context() {
  const delivered: string[] = [];
  const notes: string[] = [];
  const c = {
    home: "/nowhere",
    deliver: (t: string) => delivered.push(t),
    note: (t: string) => notes.push(t),
  } as unknown as ChatCommandContext;
  return { c, delivered, notes };
}

test("create is delivered, not run as a shell command", () => {
  const { c, delivered, notes } = context();
  runCommand("create a 6 second logo sting", c);
  expect(delivered).toEqual(["/create a 6 second logo sting"]);
  expect(notes).toEqual([]); // no "⚙ create ..." shell echo
});

test("create is in the slash menu", () => {
  expect(SLASH_COMMANDS.map((s) => s.name)).toContain("create");
});

test("btw asks without sending a prompt or interrupting the active turn", async () => {
  const { c, delivered, notes } = context();
  const questions: string[] = [];
  runCommand("btw Any progress?", {
    ...c,
    aside: async (question) => {
      questions.push(question);
      return "Still working";
    },
  });
  await Promise.resolve();
  expect(questions).toEqual(["Any progress?"]);
  expect(delivered).toEqual([]);
  expect(notes).toEqual(["btw › Any progress?", "Still working"]);
});

test("help and autocomplete both advertise the side question command", () => {
  const { c, notes } = context();
  runCommand("help", c);
  expect(notes[0]).toContain("/btw");
  expect(SLASH_COMMANDS.some((command) => command.name === "btw")).toBe(true);
});

test("approval commands require an explicit standalone answer", () => {
  const { c, notes } = context();
  const replies: boolean[] = [];
  const active = {
    ...c,
    state: { phase: "approving" } as ChatCommandContext["state"],
    respond: (answer: boolean) => replies.push(answer),
  };
  runCommand("approve nothing", active);
  runCommand("deny\napprove", active);
  expect(replies).toEqual([]);
  expect(notes).toHaveLength(2);
  runCommand("approve", active);
  runCommand("deny", active);
  expect(replies).toEqual([true, false]);
});

test("thinking opens the last thought", () => {
  const { c, notes } = context();
  const entries = [{ id: 0, kind: "thought", text: "Let me see.", ms: 1200 }];
  runCommand("thinking", { ...c, state: { entries } as unknown as ChatCommandContext["state"] });
  expect(notes).toEqual(["Let me see."]);
  runCommand("thinking maybe", c);
  expect(notes[1]).toContain("/thinking show|hide");
  expect(SLASH_COMMANDS.some((command) => command.name === "thinking")).toBe(true);
});
