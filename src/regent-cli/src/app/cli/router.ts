// The command router (cobra-equivalent): parse the global profile flag, then
// dispatch the first positional to its handler. Bare `regent` / `regent chat`
// open the interactive TUI; everything else is a one-shot command.
import { extractSpace, looksLikeOption } from "@app/cli/args.ts";
import { EXIT } from "@app/cli/exit.ts";
import { printCommandHelp, printHelp, printUnknown, printVersion } from "@app/cli/help.ts";
import { goesOn, opensChat, refuseNonInteractive } from "@app/cli/interactive.ts";
import { unknownOption, unknownWord } from "@app/cli/knownWords.ts";
import { runChat } from "@app/cli/runChat.tsx";
import { out, printError, withClient } from "@app/cli/runtime.ts";
import { agentsCommand } from "@features/agents/cli/agentsCommand.ts";
import { momCommand } from "@features/agents/cli/momCommand.ts";
import { swarmCommand } from "@features/agents/cli/swarmCommand.ts";
import { askCommand } from "@features/ask/cli/askCommand.ts";
import { autoCommand } from "@features/code/cli/autoCommand.ts";
import { codeCommand } from "@features/code/cli/codeCommand.ts";
import { completionsCommand } from "@features/completions/cli/completionsCommand.ts";
import { cronCommand } from "@features/cron/cli/cronCommand.ts";
import { debugCommand } from "@features/debug/cli/debugCommand.ts";
import { doctorCommand } from "@features/doctor/cli/doctorCommand.ts";
import { renderCommand } from "@features/documents/runtime/renderCommand.ts";
import { openCommand } from "@features/files/cli/openCommand.ts";
import { gatekeeperCommand } from "@features/gatekeeper/cli/gatekeeperCommand.ts";
import { authCommand } from "@features/gateway/cli/authCommand.ts";
import { gatewayCommand } from "@features/gateway/cli/gatewayCommand.ts";
import { generationCommand } from "@features/generation/cli/generationCommand.ts";
import { importCommand } from "@features/import/cli/importCommand.ts";
import { insightsCommand } from "@features/insights/cli/insightsCommand.ts";
import {
  configListCommand,
  configUnsetCommand,
  configValidateCommand,
} from "@features/inspect/cli/configRepairCommands.ts";
import { configSetCommand } from "@features/inspect/cli/configSetCommand.ts";
import {
  configCommand,
  modelCommand,
  skillsCommand,
} from "@features/inspect/cli/inspectCommands.ts";
import { jobsCommand } from "@features/jobs/cli/jobsCommand.ts";
import { kanbanCommand } from "@features/kanban/cli/kanbanCommand.ts";
import { keysCommand } from "@features/keys/cli/keysCommand.ts";
import { keysMove } from "@features/keys/cli/keysMove.ts";
import { libraryCommand } from "@features/library/cli/libraryCommand.ts";
import { logsCommand } from "@features/logs/cli/logsCommand.ts";
import { mcpCommand } from "@features/mcp/cli/mcpCommand.ts";
import { memoryCommand } from "@features/memory/cli/memoryCommand.ts";
import { migrateCommand } from "@features/migrate/cli/migrateCommand.ts";
import { personaCommand, personaShowAll } from "@features/persona/cli/personaCommand.ts";
import { personaProfiles } from "@features/persona/cli/personaProfiles.ts";
import {
  providersCommand,
  providersEditCommand,
} from "@features/providers/cli/providersCommand.ts";
import { sandboxCommand } from "@features/sandbox/cli/sandboxCommand.ts";
import { actingCommand } from "@features/screen/cli/actingCommand.ts";
import { hideCommand } from "@features/screen/cli/hideCommand.ts";
import { securityCommand } from "@features/security/cli/securityCommand.ts";
import { sessionsCommand } from "@features/sessions/cli/sessionsCommand.ts";
import { setupCommand } from "@features/setup/cli/setupCommand.ts";
import { needsOnboarding } from "@features/setup/domain/firstRun.ts";
import { spaceCommand, unknownSpace } from "@features/space/cli/spaceCommand.ts";
import { statusCommand } from "@features/status/cli/statusCommand.ts";
import { toolsCommand } from "@features/tools/cli/toolsCommand.ts";
import { runUpdate } from "@features/update/cli/updateCommand.ts";
import { visionCommand } from "@features/vision/cli/visionCommand.ts";
import { voiceCommand } from "@features/voice/cli/voiceCommand.ts";
import { regentHome } from "@shared/infrastructure/deacon/locate.ts";

export async function runCli(argv: readonly string[]): Promise<number> {
  const { profile, rest, commandIsLiteral, error } = extractSpace(argv);
  if (error !== null) {
    printError(error);
    return EXIT.usage;
  }
  const [command = "", ...args] = rest;
  // What follows a `--` is words, whatever it looks like.
  const after = argv.includes("--") ? argv.length - argv.indexOf("--") - 1 : 0;
  const options = args.slice(0, Math.max(0, args.length - after));
  const words = args.slice(options.length);

  // `regent <command> --help` must answer locally — never spawn the deacon just
  // to print usage (a stuck deacon used to hang the help text too).
  if (command && options.some((a) => a === "--help" || a === "-h")) {
    return printCommandHelp(command);
  }
  const mistyped =
    unknownWord(command, args) ?? unknownOption(command, options) ?? unknownSpace(profile, command);
  if (mistyped !== null) {
    printError(mistyped);
    return EXIT.usage;
  }

  // Checked before onboarding, Ink or the deacon can start.
  if (opensChat(command, args)) {
    const refused = refuseNonInteractive();
    if (refused !== null) return refused;
  }
  if (goesOn(command, args)) return runChat(profile, { newest: true });

  switch (command) {
    case "":
    case "chat": {
      // First run (fresh install — e.g. straight from the curl installer):
      // nothing here can answer yet → onboard, then chat.
      if (needsOnboarding(regentHome(profile))) {
        out("Welcome to Regent. Let's set you up.\n");
        const setupExit = await setupCommand(profile, []);
        if (setupExit !== 0) return setupExit;
        out("");
      }
      return runChat(profile);
    }
    case "model":
      return withClient(profile, (c) => modelCommand(c, args));
    case "vision":
      return withClient(profile, (c) => visionCommand(c, args));
    case "generation":
      return withClient(profile, (c) => generationCommand(c, args));
    case "providers":
      // Adding one works before there is anything to start the engine with.
      if (args[0] === "add") return providersEditCommand(profile, args);
      return withClient(profile, (c) => providersCommand(c, args));
    case "skills":
      return withClient(profile, (c) => skillsCommand(c, args));
    case "config":
      if (args[0] === "set") return configSetCommand(profile, args.slice(1));
      // unset and validate answer offline on purpose — a config bad enough to
      // stop the deacon is exactly when you need them.
      if (args[0] === "unset") return configUnsetCommand(profile, args.slice(1));
      if (args[0] === "validate") return configValidateCommand(profile);
      if (args[0] === "list") return configListCommand(profile, args.slice(1));
      return withClient(profile, (c) => configCommand(c));
    case "sessions":
      // `sessions resume <id>` opens the chat surface on an existing session.
      if (args[0] === "resume" && args[1]) {
        return runChat(profile, { chat: args.slice(1).join(" ") });
      }
      return withClient(profile, (c) => sessionsCommand(c, args));
    case "cron":
      return withClient(profile, (c) => cronCommand(c, args));
    case "jobs":
    case "job":
      return withClient(profile, (c) => jobsCommand(c, args));
    case "memory":
      return withClient(profile, (c) => memoryCommand(c, args));
    case "library":
      return libraryCommand(profile, args);
    case "import":
      return importCommand(profile, args);
    case "tools":
      return withClient(profile, (c) => toolsCommand(c, profile, args));
    case "gateway":
      return gatewayCommand(profile, args);
    case "voice":
      return voiceCommand(profile, args);
    // Retired on 2026-12-29 with its page in the browser. Remove after one release.
    case "call":
      printError(
        "`regent call` was retired. Talk to Butler in the App, or hold Ctrl + Alt in any program.",
      );
      return EXIT.usage;
    case "code":
      return codeCommand(profile, args);
    case "auto":
      return autoCommand(profile, args);
    case "practice":
    case "pointer":
      return withClient(profile, (c) => actingCommand(c, command, args));
    case "hide":
    case "unhide":
      return withClient(profile, (c) => hideCommand(c, command, args));
    case "migrate":
      return migrateCommand(profile, args);
    case "auth":
      return authCommand(profile, args);
    case "space":
      return spaceCommand(args);
    case "keys":
      // `move` asks the deacon (keys.migrations/keys.move); the others are offline.
      if (args[0] === "move") return keysMove(profile, args.slice(1));
      return keysCommand(profile, args);
    case "profile":
    case "persona": // its older name
      // Bare `profile` shows soul+about; the other words manage your profiles
      // (same profile.* and picture.* RPCs the App's Profiles page uses).
      if (["list", "create", "switch", "rename", "delete", "picture"].includes(args[0] ?? "")) {
        return withClient(profile, (c) => personaProfiles(c, args));
      }
      return withClient(profile, (c) => personaShowAll(c));
    case "soul":
      return withClient(profile, (c) => personaCommand(c, "soul", args));
    case "about":
      return withClient(profile, (c) => personaCommand(c, "about", args));
    case "status":
      return withClient(profile, statusCommand);
    case "open":
      return openCommand(args);
    case "gatekeeper":
      return withClient(profile, (c) => gatekeeperCommand(c, args));
    case "insights":
      return withClient(profile, (c) => insightsCommand(c));
    case "kanban":
      return withClient(profile, (c) => kanbanCommand(c, args));
    case "agents":
    case "agent":
    case "helpers":
      if (args[0] === "mom") return momCommand(profile, args.slice(1));
      return withClient(profile, (c) => agentsCommand(c, args));
    case "swarm":
      return withClient(profile, (c) => swarmCommand(c, args));
    case "mom":
      // Mixture-of-Models; `agents mom …` is the same.
      return momCommand(profile, args);
    case "debug":
      return debugCommand(profile);
    case "logs":
      return logsCommand(profile, args);
    case "ask":
      return askCommand(profile, words.length > 0 ? [...options, "--", ...words] : args);
    case "completions":
      return completionsCommand(args);
    case "doctor":
      return doctorCommand(profile, args);
    case "sandbox":
      return sandboxCommand(profile, args);
    case "security":
      return securityCommand(profile, args);
    case "mcp":
      return mcpCommand(profile, args);
    case "setup":
      return setupCommand(profile, args);
    case "update":
      return runUpdate(profile, args);
    case "__render":
      // Hidden internal renderer sidecar: create_document (Rust) spawns this,
      // pipes a JSON job in on stdin, reads JSON bytes out. Not user-facing.
      return renderCommand();
    case "version":
    case "--version":
    case "-v":
      return printVersion();
    case "help":
    case "--help":
    case "-h":
      return args[0] ? printCommandHelp(args[0]) : printHelp();
    default:
      return printUnknown(command, !commandIsLiteral && looksLikeOption(command));
  }
}
