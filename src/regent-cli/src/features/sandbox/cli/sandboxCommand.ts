import { EXIT } from "@app/cli/exit.ts";
import { engineError, type OwnerIo, ownerIo, terminalText } from "@app/cli/ownerIo.ts";
import { buildsCommand } from "@features/sandbox/cli/buildsCommand.ts";
import { type VmSetup, validVmSetup } from "../../../../../shared/contracts/sandboxVm.ts";

interface SessionTier {
  tier: "native" | "vm" | "host" | null;
  why: string;
}

interface SandboxStatus {
  enabled: boolean;
  vm: boolean;
  local: SessionTier;
  chat_platform: SessionTier;
  native: { ready: boolean; hint: string | null };
  vm_tier: { ready: boolean; why: string };
  vm_setup?: VmSetup | null;
  removed?: string[];
  limits: string;
  network_ceiling: string;
  labels: boolean | null;
  allow_domains: string[];
  blocked: { host: string; port: number; at_ms: number }[];
  /** May a job that runs alone start programs after it read something from
   * outside? `null`: every command's network is held, so there is no question. */
  jobs_run_programs?: boolean | null;
  builds_outside?: string[];
}

const ROOM = {
  native: "in the sandbox of this computer",
  vm: "in a small virtual computer of their own",
  host: "straight on this computer, without a sandbox",
};

const jobsSay = (on: boolean) =>
  on
    ? "may start programs also after reading the web: regent sandbox jobs off"
    : "start no programs once they read the web or a mail: regent sandbox jobs on";

/** What it means for a person. How it works inside is behind `--details`. */
function showPlain(s: SandboxStatus, io: OwnerIo): void {
  const where = (t: SessionTier) => (t.tier ? ROOM[t.tier] : "are refused");
  const row = (name: string, text: string) => io.line(`  ${name.padEnd(16)} ${text}`);
  io.line(`Sandbox: ${s.enabled ? "on" : "off"}`);
  row("your commands", where(s.local));
  if (!s.native.ready && s.native.hint) row("", terminalText(s.native.hint));
  row("messaging apps", where(s.chat_platform));
  if (s.chat_platform.tier === null && !s.vm_tier.ready) {
    row("", "they need the virtual computer: regent sandbox vm setup <local-folder>");
  }
  row("virtual computer", s.vm_tier.ready ? "ready" : terminalText(s.vm_tier.why));
  if (typeof s.jobs_run_programs === "boolean") row("jobs", jobsSay(s.jobs_run_programs));
  for (const folder of s.builds_outside ?? []) row("builds outside", terminalText(folder));
  const open = s.allow_domains.map(terminalText).join(", ");
  row("web addresses", open || "none allowed yet: regent sandbox allow <domain>");
  for (const b of s.blocked) row("", `refused just now: ${terminalText(b.host)}:${b.port}`);
  io.line("What it can't stop, and how it works: regent sandbox --details");
}

function showStatus(s: SandboxStatus, io: OwnerIo, vmOnly: boolean): void {
  const tier = (t: SessionTier) => `${t.tier ?? "refused"}: ${terminalText(t.why)}`;
  const preference = s.vm ? "prefer VM" : "prefer native";
  io.line(`Local sandbox: ${s.enabled ? `on (${preference})` : "off"}`);
  io.line(`Local commands: ${tier(s.local)}`);
  io.line(`Chat-platform commands: ${tier(s.chat_platform)}`);
  io.line(
    `Native: ${s.native.ready ? "ready" : `unavailable: ${terminalText(s.native.hint ?? "")}`}`,
  );
  io.line(`VM: ${s.vm_tier.ready ? "ready" : `unavailable: ${terminalText(s.vm_tier.why)}`}`);
  if (vmOnly) {
    if (process.platform === "win32") {
      io.line(
        "Windows boots the verified kernel and initrd.img directly. Each VM session gets a private .vhdx for /tmp (up to 512 MiB) under sandbox/vm in Regent's folder. Regent deletes it when the session ends. Native sandboxing uses no virtual disk.",
      );
    }
    return;
  }
  if (s.labels !== null) io.line(`Windows labels: ${s.labels ? "present" : "none detected"}`);
  io.line(`Native limits: ${terminalText(s.limits)}`);
  io.line(`Network: ${terminalText(s.network_ceiling)}`);
  io.line(`Proxy allowlist: ${s.allow_domains.map(terminalText).join(", ") || "empty"}`);
  if (typeof s.jobs_run_programs === "boolean") {
    io.line(`Programs in jobs after outside text: ${s.jobs_run_programs ? "on" : "off"}`);
  }
  io.line(`Recent proxy blocks (this engine): ${s.blocked.length}`);
  for (const b of s.blocked) {
    io.line(`  ${new Date(b.at_ms).toISOString()}  ${terminalText(b.host)}:${b.port}`);
  }
}

export async function sandboxCommand(
  profile: string,
  typed: readonly string[],
  io: OwnerIo = ownerIo,
): Promise<number> {
  const args = typed.filter((arg) => arg !== "--details");
  const details = args.length < typed.length;
  if (args[0] === "vm" && args[1] !== "status") return manageVm(profile, args, io);
  if (args[0] === "jobs") return setJobs(profile, args, io);
  if (args[0] === "builds") return buildsCommand(profile, args, io);
  const vmOnly = args.length === 2 && args[0] === "vm" && args[1] === "status";
  const [verb = "status", raw] = vmOnly ? ["status"] : args;
  const domain = raw?.trim();
  let question = "";
  if (verb === "allow" || verb === "deny") {
    // The engine validates and normalizes the actual proxy entry. Keep URLs,
    // flags, and terminal escapes out of the prompt and any error message.
    if (
      args.length !== 2 ||
      !domain ||
      domain.startsWith("-") ||
      !/^(?:\*\.)?[a-z0-9_:.[\]-]+$/i.test(domain)
    ) {
      io.error(
        `Use regent sandbox ${verb} <domain>. Give example.org or .example.org for subdomains.`,
      );
      return EXIT.usage;
    }
    if (verb === "allow") {
      const target = /^(?:\*?\.)/.test(domain)
        ? `all subdomains of ${domain.replace(/^\*?\./, "")}`
        : domain;
      question = `Allow sandboxed commands to reach ${target} through the proxy?`;
    }
  } else if (verb === "unlabel" && args.length === 1) {
    question =
      "Remove Windows read protections from protected paths until the next sandbox starts? Stop active sandboxes first.";
  } else if (verb !== "status" || (!vmOnly && args.length > 1)) {
    io.error("Run regent sandbox --help for usage.");
    return EXIT.usage;
  }
  if (question && !(await io.ask(question))) {
    io.error("No changes made. Run this in a terminal and confirm with y.");
    return EXIT.failure;
  }
  return io.withClient(profile, async (client) => {
    const reply = await client.call<SandboxStatus>(`sandbox.${verb}`, domain ? { domain } : {});
    if (!reply.ok) {
      io.error(engineError(reply.error));
      return EXIT.failure;
    }
    if (verb === "unlabel" && reply.value.labels !== false) {
      io.error(
        reply.value.labels
          ? "Windows labels are still present."
          : "Windows labels are unavailable on this engine.",
      );
      return EXIT.failure;
    }
    if (vmOnly || details || verb === "unlabel") showStatus(reply.value, io, vmOnly);
    else showPlain(reply.value, io);
    return EXIT.ok;
  });
}

/** `regent sandbox jobs on|off`: the App's switch in Settings, Safety. */
async function setJobs(profile: string, args: readonly string[], io: OwnerIo): Promise<number> {
  const value = args[1] === "on";
  if (args.length !== 2 || !(value || args[1] === "off")) {
    io.error("Use regent sandbox jobs on or regent sandbox jobs off.");
    return EXIT.usage;
  }
  const question =
    "Let jobs that run alone start programs also after they read a page, a mail or somebody's file? On Windows a program can send your files out.";
  if (value && !(await io.ask(question))) {
    io.error("No changes made. Run this in a terminal and confirm with y.");
    return EXIT.failure;
  }
  return io.withClient(profile, async (client) => {
    const reply = await client.call("config.set", { path: "tools.jobs_run_programs", value });
    if (!reply.ok) {
      io.error(engineError(reply.error));
      return EXIT.failure;
    }
    io.line(`Jobs ${jobsSay(value)}`);
    return EXIT.ok;
  });
}

async function manageVm(profile: string, args: readonly string[], io: OwnerIo): Promise<number> {
  const [, verb, folder] = args;
  const source = folder?.trim();
  if (
    !(verb === "setup" && args.length === 3 && source && source === terminalText(source)) &&
    !(verb === "remove" && args.length === 2)
  ) {
    io.error("Use regent sandbox vm setup <local-folder> or regent sandbox vm remove.");
    return EXIT.usage;
  }
  return io.withClient(profile, async (client) => {
    const current = await client.call<SandboxStatus>("sandbox.status", {});
    if (!current.ok) {
      io.error(engineError(current.error));
      return EXIT.failure;
    }
    const setup = current.value.vm_setup;
    if (!validVmSetup(setup)) {
      io.error("This engine has no compatible Windows VM installer.");
      return EXIT.failure;
    }
    const install = verb === "setup";
    if (install === setup.installed) {
      io.error(install ? "VM already installed. Remove it first." : "No VM installation found.");
      return EXIT.failure;
    }
    for (const file of setup.files) {
      io.line(`${file.name}  ${file.bytes} bytes  SHA-256 ${file.sha256}`);
    }
    const question = install
      ? `Install from ${source}? VM commands can read /work and write to a private /tmp disk (.vhdx, up to 512 MiB). Chat commands can use the VM.`
      : "Stop Regent's VMs, discard all session files in /tmp, revoke VM access and delete the installed boot files?";
    if (!(await io.ask(question))) {
      io.error("No changes made.");
      return EXIT.failure;
    }
    const params = install ? { source, files: setup.files, confirm: true } : { confirm: true };
    const reply = await client.call<SandboxStatus>(`sandbox.vm_${verb}`, params);
    if (!reply.ok) {
      io.error(engineError(reply.error));
      return EXIT.failure;
    }
    if (!validVmSetup(reply.value.vm_setup) || reply.value.vm_setup.installed !== install) {
      io.error("Could not verify the VM installation state. Check regent sandbox vm status.");
      return EXIT.failure;
    }
    for (const path of reply.value.removed ?? []) io.line(`Removed ${terminalText(path)}`);
    showStatus(reply.value, io, true);
    return EXIT.ok;
  });
}
