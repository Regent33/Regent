// `regent vision` — the vision model (reads screens and images) and the
// pointing model (`point_at`), each a configured provider plus a model. The
// same `speech.vision` the App's Settings → Model edits, written whole through
// the deacon's validated `config.set` (applies live, open sessions too).
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { describe, type VisionSection, withRoute } from "@features/vision/domain/visionRoutes.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

const USAGE =
  "usage: regent vision [set <provider> <model> | set auto | point <provider> <model> | point same]";

/** The slice of `config.get` this reads. */
interface VisionConfig {
  speech?: { vision?: VisionSection };
  providers?: Record<string, unknown>;
}

export async function visionCommand(client: IRpcClient, args: readonly string[]): Promise<number> {
  const [sub, provider, model, ...extra] = args;
  const known = sub === undefined || sub === "set" || sub === "point";
  if (!known || (sub !== undefined && (!provider || extra.length > 0))) {
    printError(USAGE);
    return EXIT.usage;
  }
  const cfg = await client.call<VisionConfig>("config.get", {}, 30_000);
  if (!cfg.ok) {
    printError(cfg.error.message);
    return EXIT.failure;
  }
  const section = cfg.value.speech?.vision ?? {};
  if (sub === undefined || !provider) return show(section);

  const which = sub === "set" ? "vision" : "point";
  const providers = Object.keys(cfg.value.providers ?? {});
  const next = withRoute(section, which, provider, model, providers);
  if (!next.ok) {
    printError(next.error);
    return EXIT.usage;
  }
  const res = await client.call<{ note?: string }>(
    "config.set",
    { path: "speech.vision", value: next.value },
    30_000,
  );
  if (!res.ok) {
    printError(res.error.message);
    return EXIT.usage;
  }
  const label = which === "vision" ? "vision" : "pointing";
  out(`${label}: ${style.value(describe(next.value, which))}`);
  if (res.value.note) out(style.grey(res.value.note));
  return EXIT.ok;
}

function show(section: VisionSection): number {
  out(style.heading("Vision"));
  out(`  ${style.teal("vision".padEnd(10))} ${style.value(describe(section, "vision"))}`);
  out(`             ${style.grey("reads screens and images")}`);
  out(`  ${style.teal("pointing".padEnd(10))} ${style.value(describe(section, "point"))}`);
  out(`             ${style.grey("finds things on screen to point at")}`);
  out(
    style.grey(
      "\nchange with: regent vision set <provider> <model>  ·  regent vision point <provider> <model>",
    ),
  );
  out(style.grey("back to following: regent vision set auto  ·  regent vision point same"));
  return EXIT.ok;
}
