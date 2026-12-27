import { expect, test } from "bun:test";
import { inTerminal } from "./inTerminal.ts";

test("the engine's sentences name a command, not a page of the App", () => {
  expect(
    inTerminal(
      "No API key for your chosen model: provider 'x' has no API key. Add it in Settings → API Keys, or pick another model in Settings → Model. In a terminal, `regent setup` does both.",
    ),
  ).toBe(
    "No API key for your chosen model: provider 'x' has no API key. Add it with `regent keys set`, or pick another model with `regent model set`. `regent setup` does both.",
  );
  expect(
    inTerminal(
      "The provider returned 404 — the model id or the provider's base_url is wrong. Check both in Settings → Model and try again.",
    ),
  ).toBe(
    "The provider returned 404: the model id or the provider's base_url is wrong. Check both with `regent doctor` and try again.",
  );
  expect(inTerminal("You're signed out of ChatGPT. Sign in again in Settings → API Keys.")).toBe(
    "You're signed out of ChatGPT. Sign in again with `regent providers login chatgpt`.",
  );
  expect(inTerminal("Live API key missing. Open Settings → API Keys.")).toBe(
    "Live API key missing. Use `regent keys set`.",
  );
});

test("today's way to name a page is understood too", () => {
  expect(
    inTerminal(
      "Regent has no key for OpenRouter yet. Add one in Settings, API keys, or pick another model in Settings, Model. In a terminal: `regent setup`, or `regent keys set K`.",
    ),
  ).toBe(
    "Regent has no key for OpenRouter yet. Add one with `regent keys set`, or pick another model with `regent model set`. `regent setup`, or `regent keys set K`.",
  );
  expect(inTerminal("The key was rejected. Check it in Settings, API keys, and try again.")).toBe(
    "The key was rejected. Check it with `regent keys set`, and try again.",
  );
  expect(inTerminal("Its id is wrong. Check both in Settings, Model.")).toBe(
    "Its id is wrong. Check both with `regent doctor`.",
  );
});

test("the engine is called that, and a file keeps its name", () => {
  expect(inTerminal("this deacon runs without a sandbox")).toBe(
    "this engine runs without a sandbox",
  );
  const path = "C:\\x\\regent-deacon.exe is locked";
  expect(inTerminal(path)).toBe(path);
});
