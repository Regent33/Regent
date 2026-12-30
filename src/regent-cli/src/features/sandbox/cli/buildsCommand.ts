// The projects whose own builds and tests run outside the Windows sandbox. Split
// from sandboxCommand.ts (file-size rule).
import { EXIT } from "@app/cli/exit.ts";
import { engineError, type OwnerIo, terminalText } from "@app/cli/ownerIo.ts";

interface Builds {
  builds_outside?: string[];
}

/** `regent sandbox builds [off <folder>]`: a card in a chat adds one. */
export async function buildsCommand(
  profile: string,
  args: readonly string[],
  io: OwnerIo,
): Promise<number> {
  const folder = args.slice(2).join(" ");
  const off = args[1] === "off" && folder !== "";
  if (args.length > 1 && !off) {
    io.error("Use regent sandbox builds, or regent sandbox builds off <folder>.");
    return EXIT.usage;
  }
  return io.withClient(profile, async (client) => {
    const reply = off
      ? await client.call<Builds>("sandbox.builds_off", { folder })
      : await client.call<Builds>("sandbox.status", {});
    if (!reply.ok) {
      io.error(engineError(reply.error));
      return EXIT.failure;
    }
    const folders = reply.value.builds_outside ?? [];
    io.line(
      folders.length === 0
        ? "No project builds outside the sandbox. Regent asks the first time one needs it (Windows)."
        : "Their own builds and tests run outside the sandbox, with all your rights:",
    );
    for (const one of folders) io.line(`  ${terminalText(one)}`);
    return EXIT.ok;
  });
}
