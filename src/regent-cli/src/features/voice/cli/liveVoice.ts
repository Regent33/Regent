import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { checkLive } from "./checkLive.ts";

type Model = {
  id: string;
  label: string;
  provider: string;
  key_var: string;
  workspace: boolean;
  local?: boolean;
  input_hz: number;
  output_hz: number;
  keys: { slot: number }[];
};
const LOCAL = "regent voice live set local --address ws://127.0.0.1:8080/v1/realtime?model=NAME";

type Status = { model: string; slot: number; ready: boolean; invalid: boolean; models: Model[] };

export function liveRequest(args: readonly string[]) {
  if (args.length === 1 && args[0] === "off") return { model: "off" };
  const [action, model, ...rest] = args;
  if (action !== "set" || !model || !/^[a-z0-9.-]+$/.test(model) || model === "off") return;
  // On this computer: no key, no cloud and no cost, only where it is.
  if (model === "local") {
    const [flag, address] = rest;
    if (rest.length !== 2 || flag !== "--address" || !address) return;
    return { model, workspace: address };
  }
  let slot = 1;
  let workspace = "";
  const seen = new Set<string>();
  for (let i = 0; i < rest.length; i++) {
    const flag = rest[i] ?? "";
    if (seen.has(flag)) return;
    seen.add(flag);
    if (flag === "--allow-cloud") continue;
    const value = rest[++i] ?? "";
    if (flag === "--slot" && /^[1-8]$/.test(value)) slot = Number(value);
    else if (flag === "--workspace" && /^[a-z0-9-]{1,63}$/.test(value)) workspace = value;
    else return;
  }
  if (!seen.has("--allow-cloud")) return;
  return { model, slot, workspace, consent: true };
}

export async function liveVoice(client: IRpcClient, args: readonly string[], profile = "") {
  const op = args[0] ?? "status";
  const allowed = args.length === 2 && args[1] === "--allow-cloud";
  const check = op === "test" && (args.length === 1 || allowed);
  if (check || (args.length < 2 && (op === "list" || op === "status" || op === "setup"))) {
    const status = await client.call<Status>("voice.live", {}, 15000);
    if (!status.ok) {
      printError(status.error.message);
      return EXIT.failure;
    }
    const s = status.value;
    out(
      s.invalid
        ? "Invalid selection. Run regent voice live off."
        : s.model === "off"
          ? "Live AI is off. Standard voice is active."
          : s.model === "local"
            ? "Live AI: LocalAI, on this computer · free · untested"
            : `Live AI: ${s.model} · slot ${s.slot} · ${s.ready ? "key saved, access untested" : "missing key"}`,
    );
    if (check && !allowed && s.model !== "local") {
      printError("This opens a paid provider's session. Add --allow-cloud to agree.");
      return EXIT.usage;
    }
    if (check) {
      if (!s.ready || s.invalid || s.model === "off") {
        printError("Select a live model with a saved key first.");
        return EXIT.failure;
      }
      const error = await checkLive(profile, s.model, s.slot);
      if (error) {
        printError(error);
        return EXIT.failure;
      }
      out("Provider accepted the live session. No microphone audio sent.");
      return EXIT.ok;
    }
    if (op !== "status") {
      for (const m of s.models.filter((m) => !m.local)) {
        const slots = m.keys.map((k) => k.slot).join(", ") || "none";
        out(
          `${m.id}  ${m.label} · ${m.provider} · ${m.key_var} · PCM ${m.input_hz / 1000}→${m.output_hz / 1000} kHz · slots ${slots}${m.workspace ? " · needs --workspace ID" : ""}`,
        );
      }
      out(
        "local  LocalAI, on this computer · free, offline, no key · needs a voice pipeline model",
      );
      out(`Enable it with ${LOCAL}`);
      out("Save a provider key with regent keys set NAME --stdin");
      out("Enable with regent voice live set MODEL --allow-cloud [--slot N] [--workspace ID]");
      out(
        "Test the connection without audio using regent voice live test --allow-cloud (charges may apply).",
      );
      out("Regent anywhere and Butler send microphone turns to this provider. Charges may apply.");
      out(
        "Typed messages use Regent. Work that needs tools or your screen is passed to Regent, and its answer goes to the provider to be spoken.",
      );
    }
    return s.invalid ? EXIT.failure : EXIT.ok;
  }
  const p = liveRequest(args);
  if (!p) {
    printError(
      "Usage: regent voice live list | setup | status | off | test --allow-cloud | set MODEL --allow-cloud [--slot N] [--workspace ID]",
    );
    printError(`On this computer, free: ${LOCAL}`);
    printError(
      "--allow-cloud permits sending microphone audio to a paid provider. Save keys separately using regent keys set NAME --stdin.",
    );
    return EXIT.usage;
  }
  const result = await client.call<{ note: string }>("voice.live_set", p, 15000);
  if (!result.ok) {
    printError(result.error.message);
    return EXIT.failure;
  }
  out(result.value.note);
  return EXIT.ok;
}
