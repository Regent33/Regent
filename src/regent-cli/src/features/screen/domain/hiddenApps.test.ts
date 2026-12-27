import { describe, expect, test } from "bun:test";
import { hideApp, unhideApp } from "./hiddenApps.ts";

describe("the apps kept from Regent", () => {
  test("one is added once, however it is written", () => {
    expect(hideApp([], " Signal ")).toEqual(["Signal"]);
    expect(hideApp(["Signal"], "signal.exe")).toEqual(["Signal"]);
    expect(hideApp(["1Password"], "1 password")).toEqual(["1Password"]);
    expect(hideApp(["Signal"], "WhatsApp")).toEqual(["Signal", "WhatsApp"]);
  });

  test("a name with no letters is refused, since it would hide nothing", () => {
    expect(hideApp(["Signal"], " ... ")).toBeNull();
    expect(hideApp([], ".exe")).toBeNull();
  });

  test("one is taken off the same way, and a wrong name is said to be wrong", () => {
    expect(unhideApp(["Signal", "1Password"], "1 PASSWORD")).toEqual(["Signal"]);
    expect(unhideApp(["Signal"], "Slack")).toBeNull();
  });
});
