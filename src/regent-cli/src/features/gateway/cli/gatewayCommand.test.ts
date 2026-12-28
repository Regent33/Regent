// `gateway setup` takes its bot token from a pipe only. These cover both halves
// of that: the stdin path really stores the token, and every argv path that used
// to work is refused *before* anything is written.
import { afterEach, describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { gatewayCommand } from "./gatewayCommand.ts";
import { gatewaySetup } from "./gatewaySetup.ts";

let home = "";
const priorHome = process.env.REGENT_HOME;

function freshHome(): string {
  home = mkdtempSync(join(tmpdir(), "regent-gw-"));
  process.env.REGENT_HOME = home;
  return home;
}

const envText = (): string => readFileSync(join(home, ".env"), "utf8");
const hasEnv = (): boolean => existsSync(join(home, ".env"));

afterEach(() => {
  if (home) rmSync(home, { recursive: true, force: true });
  home = "";
  if (priorHome === undefined) delete process.env.REGENT_HOME;
  else process.env.REGENT_HOME = priorHome;
});

describe("regent gateway setup", () => {
  test("--token-stdin stores the piped token, the platform, and the allowlist", () => {
    freshHome();
    const code = gatewayCommand(
      "",
      ["setup", "telegram", "--token-stdin", "--allowed-users", "4095", "--no-start"],
      () => "fake-token\n",
    );
    expect(code).toBe(0);
    expect(envText()).toContain("REGENT_TELEGRAM_TOKEN=fake-token");
    expect(envText()).toContain("REGENT_GATEWAY_PLATFORM=telegram");
    expect(envText()).toContain("REGENT_TELEGRAM_ALLOWED_USERS=4095");
    expect(envText()).not.toContain("REGENT_TELEGRAM_ALLOW_ALL");
  });

  test("in a terminal it says where the token comes from, asks for it, and saves it", async () => {
    freshHome();
    const setup = ["telegram", "--no-start"];
    const nobody = () => "";
    const started = async () => 0;
    expect(await gatewaySetup(home, setup, nobody, started, async () => "typed-token")).toBe(0);
    expect(envText()).toContain("REGENT_TELEGRAM_TOKEN=typed-token");
    freshHome();
    expect(await gatewaySetup(home, setup, nobody, started, async () => "")).toBe(1);
  });

  test("a fresh Telegram setup stays closed and a rotation keeps the operator list", () => {
    freshHome();
    const setup = ["setup", "telegram", "--token-stdin", "--no-start"];
    expect(gatewayCommand("", setup, () => "fake-token")).toBe(0);
    expect(envText()).not.toContain("ALLOW_ALL");
    writeFileSync(join(home, ".env"), "REGENT_TELEGRAM_ALLOWED_USERS=12,34\nOTHER=keep\n");
    expect(gatewayCommand("", setup, () => "rotated")).toBe(0);
    expect(envText()).toContain("REGENT_TELEGRAM_ALLOWED_USERS=12,34");
    expect(envText()).toContain("OTHER=keep");
    expect(envText()).not.toContain("ALLOW_ALL");
  });

  test("an explicit Telegram restriction removes a legacy auto-open flag", () => {
    freshHome();
    writeFileSync(join(home, ".env"), "REGENT_TELEGRAM_ALLOW_ALL=1\nOTHER=keep\n");
    const setup = ["setup", "--token-stdin", "--allowed-users", "12, 34", "--no-start"];
    expect(gatewayCommand("", setup, () => "rotated")).toBe(0);
    expect(envText()).toContain("REGENT_TELEGRAM_ALLOWED_USERS=12,34");
    expect(envText()).toContain("OTHER=keep");
    expect(envText()).not.toContain("ALLOW_ALL");
  });

  test("invalid or contradictory setup flags cannot widen policy or save anything", () => {
    freshHome();
    for (const flags of [
      ["telegram", "--allow-all"],
      ["telegram", "--allow-all", "--allowed-users", "12"],
      ["telegram", "--allowed-users", "12 34"],
      ["telegram", "--allowed-users", ""],
      ["telegram", "--allowed-users", "12,,34"],
      ["telegram", "--allowed-users", "12", "--allowed-users", "34"],
      ["slack", "--allowed-users", "12"],
      ["slack", "--key", "WHATSAPP_APP_SECRET"],
      ["slack", "--key", "REGENT_ALLOW_ALL"],
      ["slack", "--key", "SLACK_BOT_TOKEN", "--key", "SLACK_SIGNING_SECRET"],
      ["slack", "--typo"],
    ]) {
      expect(
        gatewayCommand("", ["setup", ...flags, "--token-stdin", "--no-start"], () => "fixture"),
      ).not.toBe(0);
      expect(hasEnv()).toBe(false);
    }
  });

  test("a saved global override is never silently changed or reported restricted", () => {
    freshHome();
    writeFileSync(join(home, ".env"), "REGENT_ALLOW_ALL=true\nOTHER=keep\n");
    const setup = ["setup", "telegram", "--token-stdin", "--allowed-users", "12", "--no-start"];
    expect(gatewayCommand("", setup, () => "fake-token")).not.toBe(0);
    expect(envText()).toBe("REGENT_ALLOW_ALL=true\nOTHER=keep\n");
  });

  test("webhook setup uses the keys read by the engine and never changes Telegram", () => {
    freshHome();
    writeFileSync(join(home, ".env"), "REGENT_GATEWAY_PLATFORM=telegram\n");
    for (const [id, key] of [
      ["slack", "SLACK_BOT_TOKEN"],
      ["whatsapp", "WHATSAPP_ACCESS_TOKEN"],
    ] as const) {
      expect(gatewayCommand("", ["setup", id, "--token-stdin"], () => "fake-token\n")).toBe(0);
      expect(envText()).toContain(`${key}=fake-token`);
      expect(envText()).toContain("REGENT_GATEWAY_PLATFORM=telegram");
      expect(envText()).not.toContain(`REGENT_${id.toUpperCase()}`);
    }
    expect(gatewayCommand("", ["check", "slack"])).toBe(1);
    const args = ["setup", "slack", "--key", "SLACK_SIGNING_SECRET", "--token-stdin"];
    expect(gatewayCommand("", args, () => "fake-signature")).toBe(0);
    expect(gatewayCommand("", ["check", "slack"])).toBe(0);
    expect(gatewayCommand("", ["check", "whatsapp"])).toBe(1);
  });

  test("Discord takes a bot token, and a hex public key for its commands", () => {
    freshHome();
    const save = (key: string[], value: string) =>
      gatewayCommand("", ["setup", "discord", ...key, "--token-stdin"], () => value);
    expect(save(["--key", "DISCORD_PUBLIC_KEY"], "fake-bot-token")).not.toBe(0);
    expect(hasEnv()).toBe(false);
    expect(save([], "fake-bot-token")).toBe(0);
    expect(envText()).toBe("REGENT_DISCORD_TOKEN=fake-bot-token\n");
    expect(save(["--key", "DISCORD_PUBLIC_KEY"], "ab".repeat(32))).toBe(0);
    expect(gatewayCommand("", ["check", "discord"])).toBe(0);
  });
  // The removal, proven: each of these used to save a token. A leak that has
  // already reached shell history cannot be un-leaked by a warning, so the
  // command must refuse — and refuse before touching .env.
  test("every command-line token form is refused and writes nothing", () => {
    for (const args of [
      ["setup", "telegram", "fake-arg"], // documented form
      ["setup", "--token", "fake-arg"], // documented flag
      ["setup", "fake-arg"], // bare back-compat form
      ["setup", "telegram", "fake-arg", "--token-stdin"], // both
    ]) {
      freshHome();
      expect(gatewayCommand("", args, () => "unused\n")).toBe(2);
      expect(hasEnv()).toBe(false);
      rmSync(home, { recursive: true, force: true });
    }
  });

  test("a missing --token-stdin is a usage error, not a silent empty token", () => {
    freshHome();
    expect(gatewayCommand("", ["setup", "telegram"], () => "unused\n")).toBe(1);
    expect(hasEnv()).toBe(false);
  });

  test("an empty pipe and an injected second assignment both fail closed", () => {
    freshHome();
    expect(gatewayCommand("", ["setup", "telegram", "--token-stdin"], () => "\n")).toBe(1);
    expect(hasEnv()).toBe(false);
    expect(
      gatewayCommand(
        "",
        ["setup", "telegram", "--token-stdin"],
        () => "tok\nREGENT_API_KEY=stolen\n",
      ),
    ).toBe(1);
    expect(hasEnv()).toBe(false);
  });
});
