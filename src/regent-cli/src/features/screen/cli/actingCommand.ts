// `regent practice [on|off]` and `regent pointer [slow|normal|fast]`: how
// Regent acts on the screen. The same `tools.practice` and
// `tools.pointer_speed` as the App's Settings → Safety, written through the
// deacon's validated `config.set`, so open sessions follow at once.
import { EXIT } from "@app/cli/exit.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

interface Tools {
  readonly practice?: boolean;
  readonly pointer_speed?: string;
}

const SETTINGS = {
  practice: {
    path: "tools.practice",
    name: "practice on the screen",
    hint: "Regent shows each click and key press with its own cursor and does none of them",
    words: ["on", "off"],
    read: (tools: Tools) => (tools.practice ? "on" : "off"),
    write: (word: string) => word === "on",
  },
  pointer: {
    path: "tools.pointer_speed",
    name: "pointer speed",
    hint: "how fast Regent's own cursor flies to where it points or clicks",
    words: ["slow", "normal", "fast"],
    read: (tools: Tools) => tools.pointer_speed ?? "normal",
    write: (word: string) => word,
  },
} as const;

export async function actingCommand(
  client: IRpcClient,
  verb: keyof typeof SETTINGS,
  args: readonly string[],
): Promise<number> {
  const { path, name, hint, words, read, write } = SETTINGS[verb];
  const choices = words.join("|");
  const [word, ...extra] = args;
  if (word === undefined) {
    const now = await client.call<{ tools?: Tools }>("config.get", {}, 30_000);
    if (!now.ok) {
      printError(now.error.message);
      return EXIT.failure;
    }
    out(`${name}: ${style.value(read(now.value.tools ?? {}))}`);
    out(style.grey(hint));
    out(style.grey(`change with: regent ${verb} ${choices}`));
    return EXIT.ok;
  }
  if (!(words as readonly string[]).includes(word) || extra.length > 0) {
    printError(`usage: regent ${verb} [${choices}]`);
    return EXIT.usage;
  }
  const saved = await client.call<unknown>("config.set", { path, value: write(word) }, 30_000);
  if (!saved.ok) {
    printError(saved.error.message);
    return EXIT.failure;
  }
  out(`${name}: ${style.value(word)}`);
  return EXIT.ok;
}
