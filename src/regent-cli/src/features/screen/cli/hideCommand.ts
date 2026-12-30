// `regent hide [app]` and `regent unhide <app>`: apps Regent never sees. The
// same `tools.hidden_apps` as the App's Settings → Safety, written through the
// deacon's validated `config.set`, so open sessions follow at once.
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { hideApp, unhideApp } from "@features/screen/domain/hiddenApps.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface Hidden {
  readonly supported: boolean;
  readonly apps: readonly string[];
  readonly open: readonly { readonly name: string; readonly hidden: boolean }[];
}

export async function hideCommand(
  client: IRpcClient,
  verb: "hide" | "unhide",
  args: readonly string[],
): Promise<number> {
  const name = args.join(" ").trim();
  if (verb === "unhide" && name === "") {
    printError("usage: regent unhide <app>");
    return EXIT.usage;
  }
  const now = await client.call<Hidden>("screen.hidden", {}, 30_000);
  if (!now.ok) {
    printError(now.error.message);
    return EXIT.failure;
  }
  if (name === "") return show(now.value);
  const apps = (verb === "hide" ? hideApp : unhideApp)(now.value.apps, name);
  if (!apps) {
    printError(verb === "hide" ? `"${name}" is not an app's name` : `"${name}" is not hidden`);
    return EXIT.usage;
  }
  const set = { path: "tools.hidden_apps", value: apps };
  const saved = await client.call<{ note?: string }>("config.set", set, 30_000);
  if (!saved.ok) {
    printError(saved.error.message);
    return EXIT.failure;
  }
  const after = await client.call<Hidden>("screen.hidden", {}, 30_000);
  return after.ok ? show(after.value) : EXIT.ok;
}

function show({ supported, apps, open }: Hidden): number {
  out(style.heading("Hidden from Regent"));
  if (!supported) {
    out(
      style.warn("  Windows only for now. Here, Regent takes no picture while an app is hidden."),
    );
  }
  if (apps.length === 0) out(style.grey("  nothing"));
  for (const app of apps) out(`  ${style.value(app)}`);
  if (open.length > 0) {
    out(style.heading("Open now"));
    for (const { name, hidden } of open) {
      out(`  ${style.teal(name)}${hidden ? style.grey("  hidden") : ""}`);
    }
  }
  out(style.grey("\nchange with: regent hide <app>  ·  regent unhide <app>"));
  return EXIT.ok;
}
