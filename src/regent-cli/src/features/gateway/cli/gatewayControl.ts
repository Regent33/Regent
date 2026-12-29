// `regent gateway start|stop|status|enable|disable|model`. The engine does it
// (`gateway.status`, `gateway.set`), as it does for the switch in the App, so
// the two always agree about which gateway runs and why one doesn't.
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import type { Result } from "@shared/kernel/result.ts";
import { style } from "@shared/ui/style.ts";

interface Trouble {
  readonly code: string;
  readonly app: string | null;
  readonly detail: string;
}

export interface GatewayStatus {
  readonly state: "stopped" | "starting" | "running" | "failed";
  readonly pid: number | null;
  readonly apps: readonly string[];
  readonly address: string | null;
  readonly trouble: Trouble | null;
  readonly at_login: boolean;
  /** Their own model, or null when they use the App's. */
  readonly model: string | null;
  readonly answers_with: string;
}

/** Longer than the engine waits for a gateway to say how its start went. */
const PATIENCE_MS = 30_000;

/** What is wrong, and what to do about it. */
export function inWords({ code, app, detail }: Trouble): string {
  const where = app ?? "the app";
  switch (code) {
    case "nothing_set_up":
      return "no messaging app is set up yet: regent gateway setup telegram --token-stdin";
    case "refused":
      return `${where} refused the key you saved. Save a new one: regent gateway setup ${where} --token-stdin (${detail})`;
    case "busy":
      return `another program is using the same ${where} bot. Stop that one first`;
    case "offline":
      return `${where} can't be reached right now. Regent keeps trying (${detail})`;
    case "address":
      return `another program uses ${detail}, where the other apps send their messages. Change http.bind, or close that program`;
    case "config":
      return `the settings can't be used: ${detail}`;
    case "no_program":
      return "the gateway program is missing. Install Regent again";
    default:
      return `it ended by itself${detail ? `: ${detail}` : ""}`;
  }
}

function show(status: GatewayStatus): void {
  const { state, pid, apps, address, trouble } = status;
  const about = apps.length > 0 ? `, answering in ${apps.join(", ")}` : "";
  if (state === "running") out(`${style.teal("●")} gateway running (pid ${pid})${about}`);
  else if (state === "starting") out(`${style.gold("●")} gateway starting`);
  else if (state === "failed") out(`${style.fail("●")} gateway not running`);
  else out(`${style.grey("○")} gateway not running`);
  if (address)
    out(style.grey(`  apps with a web address send to ${address}/webhook/<app>, through a tunnel`));
  if (trouble) printError(inWords(trouble));
  const model = status.model ?? `${status.answers_with} (the same as in the App)`;
  out(style.grey(`  model: ${model}`));
  out(style.grey(`  starts when you sign in: ${status.at_login ? "yes" : "no"}`));
}

type Answer = Promise<Result<GatewayStatus>>;

const ask = (client: IRpcClient): Answer =>
  client.call<GatewayStatus>("gateway.status", {}, PATIENCE_MS);
const set = (client: IRpcClient, change: Record<string, unknown>): Answer =>
  client.call<GatewayStatus>("gateway.set", change, PATIENCE_MS);

function act(client: IRpcClient, verb: string, launcher: string): Answer {
  switch (verb) {
    case "start":
      return set(client, { on: true });
    case "stop":
      return set(client, { on: false });
    case "enable":
      return set(client, { at_login: true, launcher });
    case "disable": // off means off: now, and the next time you sign in
      return set(client, { at_login: false, on: false });
    default:
      return ask(client);
  }
}

export async function gatewayControl(
  client: IRpcClient,
  [verb = "status", value]: readonly string[],
  launcher: string,
): Promise<number> {
  if (verb === "model" && value !== undefined) {
    const model = ["same", "app", "default"].includes(value) ? null : value;
    const saved = await client.call("config.set", { path: "gateway.model", value: model });
    if (!saved.ok) {
      printError(saved.error.message);
      return 1;
    }
  }
  const now = await act(client, verb, launcher);
  if (!now.ok) {
    printError(now.error.message);
    return 1;
  }
  if (verb === "model") {
    const { model, answers_with } = now.value;
    out(
      model
        ? `messaging apps answer with ${style.teal(model)}`
        : `messaging apps answer with the App's model, ${style.teal(answers_with)}`,
    );
    out(style.grey("  change it: regent gateway model <provider>/<model>, or: same"));
    return 0;
  }
  show(now.value);
  return verb === "start" && now.value.state === "failed" ? 1 : 0;
}
