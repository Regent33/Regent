// `regent auto [on|off]`: Auto mode, the SAME `tools.auto_approve` setting as
// `regent code settings auto` and the desktop app's Safety toggle.
// `regent auto careful [on|off]`: ask only before what can't be undone
// (`tools.ask_before_final`), the toggle under it. Both are set through the
// deacon's validated `config.set`, so they apply live to open sessions.
import { out, printError, withClient } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface Tools {
  readonly auto_approve?: boolean;
  readonly ask_before_final?: boolean;
}

export async function autoCommand(profile: string, args: readonly string[]): Promise<number> {
  const careful = args[0] === "careful";
  const [value, ...extra] = careful ? args.slice(1) : args;
  if (value === undefined) {
    return withClient(profile, showAuto);
  }
  if ((value === "on" || value === "off") && extra.length === 0) {
    const on = value === "on";
    return withClient(profile, (client) =>
      careful ? setCareful(client, on) : setAuto(client, on),
    );
  }
  printError("usage: regent auto [careful] [on|off]");
  return 1;
}

async function showAuto(client: IRpcClient): Promise<number> {
  const res = await client.call<{ tools?: Tools }>("config.get", {}, 30_000);
  if (!res.ok) {
    printError(res.error.message);
    return 1;
  }
  const state = (on: boolean | undefined) => style.value(on === true ? "on" : "off");
  out(`auto mode: ${state(res.value.tools?.auto_approve)}`);
  out(
    style.grey(
      "approve every tool action without prompting: applies live to open sessions and the gateway",
    ),
  );
  out(`ask before what can't be undone: ${state(res.value.tools?.ask_before_final)}`);
  out(
    style.grey(
      "on the screen, ask only before sending, deleting, paying, passwords and closing unsaved work",
    ),
  );
  out(style.grey("change with: regent auto on|off · regent auto careful on|off"));
  return 0;
}

async function set(client: IRpcClient, path: string, value: boolean): Promise<boolean> {
  const res = await client.call<{ note: string }>("config.set", { path, value }, 30_000);
  if (!res.ok) {
    printError(res.error.message);
  }
  return res.ok;
}

async function setAuto(client: IRpcClient, enabled: boolean): Promise<number> {
  if (!(await set(client, "tools.auto_approve", enabled))) {
    return 1;
  }
  out(`auto mode ${style.value(enabled ? "on" : "off")}`);
  if (enabled) {
    out(
      style.warn(
        "  ⚠ Regent will now run dangerous actions without asking. Turn off: regent auto off",
      ),
    );
  }
  return 0;
}

async function setCareful(client: IRpcClient, enabled: boolean): Promise<number> {
  if (!(await set(client, "tools.ask_before_final", enabled))) {
    return 1;
  }
  out(`ask before what can't be undone: ${style.value(enabled ? "on" : "off")}`);
  return 0;
}
