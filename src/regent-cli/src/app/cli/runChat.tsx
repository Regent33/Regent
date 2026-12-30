import { EXIT } from "@app/cli/exit.ts";
import { CLI_VERSION } from "@app/cli/help.ts";
import { out, printError } from "@app/cli/runtime.ts";
import { buildContainer } from "@app/di/container.ts";
import { App } from "@app/presentation/App.tsx";
import { chatId, latestChat } from "@features/sessions/data/chats.ts";
import { checkForUpdateNotice } from "@features/update/data/checkForUpdate.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { logger } from "@shared/infrastructure/logger/logger.ts";
// The interactive chat path: build the container (locate + spawn the deacon),
// render the Ink app, and close the transport on exit. Bare `regent` and
// `regent chat` route here.
import { render } from "ink";

/** `chat`: the one to open again, by its id or the start of it. `newest`: the last one. */
export async function runChat(
  profile: string,
  opens: { readonly chat?: string; readonly newest?: boolean } = {},
): Promise<number> {
  const deps = await buildContainer(profile, { stays: true });
  if (!deps.ok) {
    printError(deps.error.message);
    return 1;
  }
  logger.info({ operation: "bootstrap", outcome: "success", profile: profile || "(default)" });
  const { client } = deps.value;
  const earlier = opens.chat
    ? await chatId(client, opens.chat)
    : opens.newest
      ? await latestChat(client)
      : undefined;
  if (!earlier && (opens.chat || opens.newest)) {
    if (opens.newest)
      printError("there is no earlier chat to go on with: `regent` opens a new one");
    await client.close();
    return EXIT.failure;
  }
  // In dev (`bun run dev`), Bun echoes the script command (`$ bun run …`) above
  // our UI; clear it so the CLI opens clean like the compiled binary does.
  // \x1b[3J clears scrollback (needed by VS Code's xterm), \x1b[2J the viewport,
  // \x1b[H homes the cursor. The compiled build sets DEV="false" and skips this.
  if (process.env.DEV !== "false") process.stdout.write("\x1b[3J\x1b[2J\x1b[H");
  // Kick off the notify-only update check at startup (cached, bounded, and
  // fail-silent). It runs alongside the UI and never blocks it; its one
  // actionable line, if any, prints after the chat surface tears down so it
  // isn't wiped by the screen clear above. Any failure resolves to null.
  const updateNotice = checkForUpdateNotice(client, CLI_VERSION).catch(() => null);
  // exitOnCtrlC:false — the chat owns Ctrl-C (interrupt, then double-tap to
  // exit). Without this, Ink quits on the first press before our handler runs.
  let code: number = EXIT.ok;
  const failed = () => {
    code = EXIT.failure;
  };
  const app = render(
    <App client={client} resumeSessionId={earlier} home={regentHome(profile)} onFail={failed} />,
    { exitOnCtrlC: false },
  );
  await app.waitUntilExit();
  const notice = await updateNotice;
  await client.close();
  out(""); // newline after the alt-region tears down
  if (notice) out(notice);
  return code;
}
