// "✓ about you cleared" was said while the name and the city stayed.
import { expect, test } from "bun:test";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { personaCommand } from "./personaCommand.ts";

test("about clear clears every part", async () => {
  const kept: Record<string, string> = {
    about: "general words",
    "about.identity": "My name is Ana",
    "about.goals": "",
    soul: "Be brief",
  };
  const client = {
    call: async (method: string, { key, content }: { key: string; content: string }) => {
      if (method === "persona.set") kept[key] = content;
      return { ok: true, value: { content: kept[key] ?? "" } };
    },
  } as unknown as IRpcClient;
  const before = { ...kept };
  expect(await personaCommand(client, "about", ["clear"], async () => "")).toBe(1);
  expect(await personaCommand(client, "soul", ["clear"], async () => "n")).toBe(1);
  expect(kept).toEqual(before);
  expect(await personaCommand(client, "about", ["clear"], async () => "y")).toBe(0);
  expect(kept).toEqual({ about: "", "about.identity": "", "about.goals": "", soul: "Be brief" });
});
