// `regent gateway setup|check|start|stop|status|enable|disable|model`: the
// program that answers in the messaging apps. Keys are saved by `gatewaySetup`;
// switching it is the engine's work (`gatewayControl`).
import { printError, withClient } from "@app/cli/runtime.ts";
import { type ReadSecret, readStdin } from "@app/cli/secretStdin.ts";
import { lastingPath } from "@features/update/cli/context.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";
import { gatewayControl } from "./gatewayControl.ts";
import { gatewayCheck, gatewaySetup } from "./gatewaySetup.ts";

const VERBS = ["start", "stop", "status", "enable", "disable", "model"];

export function gatewayCommand(
  profile: string,
  args: string[],
  readSecret: ReadSecret = readStdin,
): number | Promise<number> {
  const home = regentHome(profile);
  const control = (words: string[]) =>
    withClient(profile, (client) => gatewayControl(client, words, lastingPath()));
  const [verb = "status", ...rest] = args;
  if (verb === "check") return gatewayCheck(home, rest);
  if (verb === "setup") return gatewaySetup(home, rest, readSecret, () => control(["start"]));
  if (VERBS.includes(verb) && rest.length <= (verb === "model" ? 1 : 0))
    return control([verb, ...rest]);
  printError("usage: regent gateway setup|check|start|stop|status|enable|disable|model");
  return 1;
}
