// The live call's settings under `regent voice`: its voice (`tts`, `voices`),
// how it hears you (`stt`), the keys each uses (`keys`), Regent anywhere's
// Ctrl + Alt switch (`anywhere`) and "Hey Regent" (`wake`). Split from
// voiceCommand (file-size rule).
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";
import { callListenStt, callVoiceKeys } from "./callListenCommand.ts";
import { callVoiceTts, callVoiceVoices } from "./callVoiceCommand.ts";

interface Anywhere {
  readonly enabled: boolean;
  readonly consent: "allowed" | "declined" | null;
  readonly wake?: boolean;
}

/** Regent anywhere as one line. */
export function describeAnywhere(a: Anywhere): string {
  if (!a.enabled) return "off";
  return a.consent === "allowed" ? "on" : "on (asks the first time you hold Ctrl + Alt)";
}

/** "Hey Regent" as one line. It opens Regent anywhere, so it needs that on. */
export function describeWake(a: Anywhere): string {
  return a.wake === true && a.enabled ? "on (the microphone stays open on this computer)" : "off";
}

/** `voice wake [on|off]`: say "Hey Regent" to talk. */
async function wake(client: IRpcClient, args: readonly string[]): Promise<number> {
  const [want, ...extra] = args;
  if (extra.length > 0 || (want !== undefined && want !== "on" && want !== "off")) {
    printError("usage: regent voice wake [on|off]");
    return EXIT.usage;
  }
  if (want !== undefined) {
    const set = await client.call("voice.anywhere_set", { wake: want === "on" }, 15_000);
    if (!set.ok) {
      printError(set.error.message);
      return EXIT.usage;
    }
    out(
      style.grey(
        want === "on"
          ? "saved; starts when the App next starts (or at once from its Settings)"
          : "saved; the App closes the microphone within 10 seconds",
      ),
    );
  }
  const res = await client.call<Anywhere>("voice.anywhere", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return EXIT.failure;
  }
  out(`${style.teal("hey regent".padEnd(12))} ${style.value(describeWake(res.value))}`);
  out(
    style.grey(
      "Listens for the phrase on this computer only. Nothing is sent anywhere until it hears it.",
    ),
  );
  return EXIT.ok;
}

/** `voice anywhere [on|off]`: hold Ctrl + Alt in any app to talk. */
async function anywhere(client: IRpcClient, args: readonly string[]): Promise<number> {
  const [want, ...extra] = args;
  if (extra.length > 0 || (want !== undefined && want !== "on" && want !== "off")) {
    printError("usage: regent voice anywhere [on|off]");
    return EXIT.usage;
  }
  if (want !== undefined) {
    const set = await client.call<{ note?: string }>(
      "voice.anywhere_set",
      { enabled: want === "on" },
      15_000,
    );
    if (!set.ok) {
      printError(set.error.message);
      return EXIT.usage;
    }
    out(style.grey("saved; the App applies it when it next starts (or at once from its Settings)"));
  }
  const res = await client.call<Anywhere>("voice.anywhere", {}, 15_000);
  if (!res.ok) {
    printError(res.error.message);
    return EXIT.failure;
  }
  out(`${style.teal("anywhere".padEnd(12))} ${style.value(describeAnywhere(res.value))}`);
  return EXIT.ok;
}

export function callCommand(
  client: IRpcClient,
  sub: string,
  args: readonly string[],
): Promise<number> {
  switch (sub) {
    case "tts":
      return callVoiceTts(client, args);
    case "voices":
      return callVoiceVoices(client, args);
    case "stt":
      return callListenStt(client, args);
    case "keys":
      return callVoiceKeys(client, args);
    case "wake":
      return wake(client, args);
    default:
      return anywhere(client, args);
  }
}
