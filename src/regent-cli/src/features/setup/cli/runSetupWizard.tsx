import { mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { out, printError, withClient } from "@app/cli/runtime.ts";
import { explainConfigFailure } from "@features/inspect/cli/deaconConfig.ts";
import { fetchCatalog, localModels, serverAddress } from "@features/setup/domain/catalog.ts";
import { markSetupDone } from "@features/setup/domain/firstRun.ts";
import { markOwn } from "@features/setup/domain/ownFolder.ts";
import { keyVarFor, writeConfig, writeEnv } from "@features/setup/domain/writeSetup.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { style } from "@shared/ui/style.ts";
// Mounts the Ink setup wizard: fetch the supported-provider catalog from the
// deacon, run the staged pickers, persist the choice through the same
// writeSetup path as the flag-driven flow, and print the familiar summary.
import { render } from "ink";
import { SetupWizard, type WizardResult } from "../presentation/SetupWizard.tsx";
import { summary } from "./setupOutput.ts";

/** 0 = saved · 1 = user cancelled · 2 = wizard unavailable (no deacon /
 * catalog) — the caller falls back to the linear prompt flow on 2. */
export async function runSetupWizard(profile: string): Promise<number> {
  let ran = false;
  const code = await withClient(profile, async (client) => {
    const catalog = await fetchCatalog(client);
    if (!catalog.ok) {
      printError(`cannot load provider catalog: ${catalog.error.message}`);
      return 2;
    }
    ran = true;

    let result: WizardResult | null = null;
    const app = render(
      <SetupWizard
        catalog={catalog.value}
        defaultHome={regentHome(profile)}
        onDone={(r) => {
          result = r;
        }}
      />,
    );
    await app.waitUntilExit();

    const picked = result as WizardResult | null;
    if (picked === null) {
      out(style.grey("setup cancelled. `regent setup` starts it again."));
      return 1;
    }

    const home = picked.home;
    // First the folder: a pointer to one that can't be made would stop every
    // command after this one.
    mkdirSync(home, { recursive: true });
    // A non-default data directory sticks via `~/.regent/.home` (read by
    // regentHome before config exists). REGENT_HOME env / -p still win —
    // don't write a pointer those would silently override.
    if (!profile && home !== regentHome(profile)) {
      if (process.env.REGENT_HOME) {
        out(
          style.warn(
            `REGENT_HOME is set in your environment (${process.env.REGENT_HOME}): it overrides this choice; unset it or update it to ${home}`,
          ),
        );
      } else {
        const def = join(homedir() || ".", ".regent");
        mkdirSync(def, { recursive: true });
        writeFileSync(join(def, ".home"), `${home}\n`);
      }
    }
    if (home !== join(homedir() || ".", ".regent")) markOwn(home);
    const { provider, model, key, baseUrl } = picked;
    writeEnv(home, keyVarFor(home, provider, baseUrl, key !== ""), key);
    const saved = writeConfig(home, provider, model, baseUrl, true, key !== "");
    if (saved.status !== "ok") {
      printError(explainConfigFailure(saved));
      return 1;
    }
    markSetupDone(home);

    // The self-introduction lands in the `about` persona row — the same
    // profile the agent renders into every session's prompt.
    let firstName = "";
    if (picked.about !== "") {
      const saved = await client.call(
        "persona.set",
        { key: "about", content: picked.about },
        15_000,
      );
      if (!saved.ok) out(style.warn(`could not save your intro: ${saved.error.message}`));
      // "I'm Sam" / "my name is Sam" / "call me Sam" — else the first
      // capitalized word that isn't the pronoun "I".
      firstName =
        picked.about.match(/(?:i'?m|i am|name(?:'s| is)?|call me)\s+([A-Za-z][\w-]*)/i)?.[1] ??
        picked.about.match(/\b(?!I\b)[A-Z][\w-]*/)?.[0] ??
        "";
    }

    if (firstName) {
      out("");
      out(
        `${style.teal("♚")} All right, ${style.bold(firstName)}: crown fitted, court assembled, memory primed.`,
      );
      out(style.grey("  I'll remember what you told me. Change it anytime with `regent profile`."));
    }
    const keyless = catalog.value.find((p) => p.name === provider)?.needs_key === false;
    const address = keyless ? serverAddress(provider, baseUrl) : undefined;
    const silent = address && !(await localModels(provider, address)) ? address : undefined;
    const keyVar = keyVarFor(home, provider, baseUrl, false);
    summary({ home, provider, model, baseUrl, key, isLocal: keyless, keyVar, silent });
    return 0;
  });
  // withClient failing before our callback ran (no deacon binary, dead
  // health check) must not strand the user — signal "unavailable".
  return ran || code === 2 ? code : 2;
}
