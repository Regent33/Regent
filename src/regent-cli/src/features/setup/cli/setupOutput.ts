// Console output for the linear setup flow: the banner, section headers, the
// Ollama probe and the completion summary.
import { out } from "@app/cli/runtime.ts";
import { nothingAt } from "@features/setup/domain/catalog.ts";
import { GENERIC_KEY_VAR } from "@features/setup/domain/providerKeys.ts";
import { style } from "@shared/ui/style.ts";

/** What a server you run has. Said out loud when it is off or empty. */
export function showServer(name: string, address: string, models: string[] | undefined): void {
  const said = models
    ? models.length > 0
      ? `it has: ${models.join(", ")}`
      : "it has no models yet"
    : nothingAt(name, address);
  out(`  ${style.grey(said)}`);
}

const BOX_WIDTH = 52;

// A boxed teal banner (setup-header style).
export function banner(title: string): void {
  const inner = BOX_WIDTH - 2;
  const label = `♚  ${title}`;
  const pad = " ".repeat(Math.max(0, inner - 1 - label.length));
  out("");
  out(style.teal(`╭${"─".repeat(inner)}╮`));
  out(`${style.teal("│")} ${style.bold(label)}${pad}${style.teal("│")}`);
  out(style.teal(`╰${"─".repeat(inner)}╯`));
  out("");
}

// A named section header with a rule and a one-line description.
export function section(title: string, description: string): void {
  out(style.heading(title));
  out(style.teal("━".repeat(BOX_WIDTH)));
  out(`${style.grey(description)}\n`);
}

// The completion summary: what was written, what is still missing, what comes
// next. Without its key Regent can't answer, so that is not "complete".
export function summary(made: {
  home: string;
  provider: string;
  model: string;
  baseUrl: string;
  key: string;
  isLocal: boolean;
  keyVar: string;
  /** The address of a server of yours that doesn't answer. */
  silent: string | undefined;
}): void {
  const { home, provider, model, baseUrl, key, isLocal, keyVar, silent } = made;
  const ready = isLocal ? !silent : key !== "";
  out("");
  out(
    ready
      ? style.pass("✓ Setup complete")
      : style.warn(
          silent
            ? "! Saved, but Regent can't answer yet: the server doesn't"
            : "! Saved, but one thing is missing: the API key. Regent can't answer without it",
        ),
  );
  out(`  ${style.grey("home:    ")} ${home}`);
  out(`  ${style.grey("provider:")} ${provider}`);
  out(`  ${style.grey("model:   ")} ${model}`);
  if (baseUrl) out(`  ${style.grey("address: ")} ${baseUrl}`);
  const keyState = key ? "set" : isLocal ? style.grey("not needed") : style.warn("none yet");
  out(`  ${style.grey("api key: ")} ${keyState}`);
  out("");
  if (ready) {
    out("Optional live AI for Regent anywhere and Butler: regent voice setup live");
    out(`  Next: ${style.teal("regent doctor")}  →  ${style.teal("regent chat")}`);
  } else if (silent) {
    out(`  Next: start it, then ${style.teal("regent doctor")}`);
  } else {
    // The generic one is saved by setup itself, never by `keys set`.
    const save =
      keyVar === GENERIC_KEY_VAR ? "regent setup --key-stdin" : `regent keys set ${keyVar}`;
    out(`  Next: save the key with ${style.teal(save)}`);
  }
  out("");
}

/** Why setup stopped: a shell REGENT_API_KEY would shadow whatever Regent saves for `baseUrl`. */
export function shellKeyRefusal(baseUrl: string): string {
  return [
    `the REGENT_API_KEY set in your shell overrides any key Regent saves, so a key for ${baseUrl} would be shadowed.`,
    `  Either use it for ${baseUrl} (answer yes when asked, or pass the same value with --key-stdin),`,
    "  or remove it, then run setup again. Nothing was changed.",
    "    PowerShell: Remove-Item Env:REGENT_API_KEY",
    "                [Environment]::SetEnvironmentVariable('REGENT_API_KEY', $null, 'User')",
    "    POSIX:      unset REGENT_API_KEY   (and delete it from your shell profile)",
  ].join("\n");
}
