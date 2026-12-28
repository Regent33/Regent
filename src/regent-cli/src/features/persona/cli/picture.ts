// The picture of a profile (`regent profile picture`) or an agent (`regent
// agents picture`): any PNG, JPG or WebP. The engine cuts it to a square, so
// the App shows the same one.
import { readFileSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { EXIT } from "@app/cli/exit.ts";
import { engineError } from "@app/cli/ownerIo.ts";
import { out, printError } from "@app/cli/runtime.ts";
import type { IRpcClient } from "@shared/kernel/contracts.ts";
import { style } from "@shared/ui/style.ts";

/** The engine takes no bigger file either. */
const MAX_BYTES = 20 * 1024 * 1024;

/** The photo as the engine takes it, or why it can't. */
function photoAt(path: string): { photo: string } | { problem: string } {
  try {
    if (statSync(path).size > MAX_BYTES) return { problem: "the photo is over 20 MB" };
    return { photo: readFileSync(path).toString("base64") };
  } catch {
    return { problem: `can't read ${path}` };
  }
}

export async function pictureCommand(
  client: IRpcClient,
  owner: "profile" | "agent",
  args: readonly string[],
): Promise<number> {
  const [name, file] = args;
  if (!name || !file) {
    const command = owner === "profile" ? "profile" : "agents";
    printError(`usage: regent ${command} picture <name> <file | remove>`);
    return EXIT.usage;
  }
  const removing = file === "remove";
  const picture = removing ? { remove: true } : photoAt(resolve(file));
  if ("problem" in picture) {
    printError(picture.problem);
    return EXIT.failure;
  }
  const res = await client.call("picture.set", { owner, name, ...picture }, 60_000);
  if (!res.ok) {
    printError(engineError(res.error));
    return EXIT.failure;
  }
  out(`${style.pass("✓")} ${removing ? "took away the picture of" : "new picture for"} ${name}`);
  return EXIT.ok;
}
