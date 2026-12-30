import { expect, test } from "bun:test";
import { memoryLines, origin } from "./agentMemory.ts";

const note = {
  id: 7,
  content: "Prices in pesos",
  source: "task",
  about: null,
  outside: null,
  waits: false,
};

test("every note says where it came from", () => {
  expect(origin({ ...note, source: "owner" })).toBe("from you");
  expect(origin({ ...note, about: "Menu" })).toBe('learned in "Menu"');
  expect(origin({ ...note, source: "sent_back", about: "Menu" })).toBe(
    'you said it when "Menu" came back',
  );
  expect(origin({ ...note, outside: "a web page" })).toBe("from a web page");
});

test("what waits for a yes stands apart from what is remembered", () => {
  const wish = { ...note, id: 8, content: "Closed on Mondays", outside: "a web page", waits: true };
  const lines = memoryLines("cook", [wish, note], 15, 2000).join("\n");
  expect(lines.indexOf("Prices in pesos")).toBeLessThan(lines.indexOf("waits for your yes"));
  expect(lines.indexOf("waits for your yes")).toBeLessThan(lines.indexOf("Closed on Mondays"));
  expect(lines).toContain("15 of 2000 characters used");
  expect(memoryLines("cook", [], 0, 2000)[0]).toContain("remembers nothing yet");
});
