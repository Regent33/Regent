// The security posture, as data (plan C.3).
//
// Framing, stated honestly: this is OBSERVABILITY, not enforcement. Nothing here
// makes Regent safer — it makes what is already true visible, which matters
// because a control nobody can observe is a control nobody can rely on.
//
// Two rules the first draft of the plan got wrong and this encodes:
//   * "safe" is CONTEXTUAL. A loopback listener with a strong token is not the
//     same finding as an unauthenticated one bound to 0.0.0.0.
//   * booleans must parse the way the runtime parses them, not the way
//     JavaScript coerces them.

export type Status = "default" | "review" | "unsafe";

export interface Control {
  readonly control: string;
  /** What it is called on the screen, where `control` is a variable's name. */
  readonly label?: string;
  /** Already redacted where it is a secret — presence, never the value. */
  readonly value: string;
  readonly origin: "env" | "config.yaml" | "default";
  readonly status: Status;
  readonly note: string;
}

/** Matches the Rust `env_flag` helper. `REGENT_SANDBOX=0` is not "on". */
export function envFlag(v: string | undefined): boolean {
  return v !== undefined && ["1", "true", "yes"].includes(v.trim().toLowerCase());
}

/** A value that is an actual command, not a redaction marker or an empty one. */
function isRealCommand(v: string): boolean {
  const t = v.trim();
  return t !== "" && t !== "<unset>" && t !== "<redacted>";
}

type Env = Record<string, string | undefined>;
/** Effective config values, keyed by dotted path — from the Rust descriptor. */
export type ConfigValues = Record<string, unknown>;

function envControl(
  env: Env,
  name: string,
  label: string,
  whenSet: Status,
  note: string,
  safeNote = "not set",
): Control {
  const on = envFlag(env[name]);
  return {
    control: name,
    label,
    value: on ? "on" : "off",
    origin: on ? "env" : "default",
    status: on ? whenSet : "default",
    note: on ? note : safeNote,
  };
}

/**
 * The HTTP listener, judged in context rather than by a single boolean: not
 * enabled is nothing; loopback with a token is a deliberate choice worth seeing;
 * a non-loopback bind or a missing token is the actual finding.
 */
function httpControl(cfg: ConfigValues): Control {
  const enabled = cfg["http.enabled"] === true;
  const bind = String(cfg["http.bind"] ?? "");
  const hasToken = cfg["http.token"] === "<set>";
  if (!enabled) {
    return {
      control: "http listener",
      value: "off",
      origin: "default",
      status: "default",
      note: "no other program can reach Regent over the network",
    };
  }
  const loopback = /^(127\.|::1|localhost)/.test(bind) || bind === "";
  const status: Status = loopback && hasToken ? "review" : "unsafe";
  const note = !hasToken
    ? "listener is ON with NO token: anything that can reach it can drive the agent"
    : loopback
      ? "listener is on, loopback-bound and token-protected"
      : `listener is on and bound to ${bind}: reachable beyond this machine`;
  return {
    control: "http listener",
    value: `on · bind=${bind || "(default)"} · token=${hasToken ? "set" : "MISSING"}`,
    origin: "config.yaml",
    status,
    note,
  };
}

/** The mouse and the keyboard. The terminal and the App turn them on unless the
 * variable says no (`buildEnv`), so not set is on; this once said "off". */
function handsControl(env: Env, unasked: boolean): Control {
  const set = env.REGENT_COMPUTER_USE;
  const on = set === undefined || envFlag(set);
  return {
    control: "REGENT_COMPUTER_USE",
    label: "mouse and keyboard",
    value: on ? "on" : "off",
    origin: set === undefined ? "default" : "env",
    status: on && set !== undefined ? "review" : "default",
    note: !on
      ? "Regent can't use them"
      : unasked
        ? "Regent can use them, and Auto mode lets him without asking"
        : "Regent can use them, and asks you before he does. REGENT_COMPUTER_USE=0 turns it off",
  };
}

/** Every control, in reporting order. `cfg` comes from `regent-deacon config describe`. */
export function posture(cfg: ConfigValues, env: Env): Control[] {
  const autoConfig = cfg["tools.auto_approve"] === true;
  const autoEnv = envFlag(env.REGENT_AUTO_APPROVE);
  const careful = cfg["tools.ask_before_final"] === true;
  // Hook commands are redacted in the descriptor (they can carry a token in
  // their arguments), so the value is the marker "<set>" / "<unset>", never the
  // command. Testing for a non-empty string would call every install hooked,
  // because "<unset>" is a perfectly non-empty string.
  const hooks = ["tools.hook_tool_start", "tools.hook_tool_complete"].filter(
    (k) => cfg[k] === "<set>" || (typeof cfg[k] === "string" && isRealCommand(cfg[k] as string)),
  );
  const backend = env.REGENT_TERMINAL_BACKEND ?? "local";
  const sandboxed = cfg["sandbox.enabled"] !== false;
  const jobs = cfg["tools.jobs_run_programs"] === true;

  return [
    {
      control: "approvals",
      value: autoConfig || autoEnv ? "AUTO-APPROVED" : "prompted",
      origin: autoEnv ? "env" : autoConfig ? "config.yaml" : "default",
      status: autoConfig || autoEnv ? "unsafe" : "default",
      note:
        autoConfig || autoEnv
          ? careful
            ? "tools ask only before what can't be undone (ask_user still reaches you)"
            : "asks only before spending money, and before the riskiest steps once it has read something from outside"
          : careful
            ? "risky steps such as deleting folders or publishing ask first; on the screen, only what can't be undone"
            : "risky steps such as deleting folders, publishing or spending money ask first",
    },
    envControl(
      env,
      "REGENT_UNSAFE_NO_SANDBOX",
      "files outside the chat's folder",
      "unsafe",
      "Regent reaches files outside the folder a chat is about",
      "Regent stays in the folder a chat is about",
    ),
    {
      control: "REGENT_SANDBOX",
      label: "only ever in a sandbox",
      value: envFlag(env.REGENT_SANDBOX) ? "on" : "off",
      origin: envFlag(env.REGENT_SANDBOX) ? "env" : "default",
      status: "default",
      // Not a finding either way. The note names what the flag covers because
      // it once did NOT cover cron, board workers or `regent mcp serve` — those
      // built their catalog on a path that skipped enforcement (fixed
      // 2026-07-31; see docs/audits/approval-sandbox-boundary-2026-07-31.md §4).
      note: envFlag(env.REGENT_SANDBOX)
        ? "host `local` backend refused: sessions, cron, board workers and `regent mcp serve`"
        : "without a sandbox he still runs commands, and asks only before the risky ones",
    },
    {
      control: "command sandbox",
      value: sandboxed ? "on" : "off",
      origin: sandboxed ? "default" : "config.yaml",
      status: sandboxed ? "default" : "unsafe",
      note: sandboxed
        ? "commands run in the sandbox; `regent sandbox status` shows which kind"
        : "commands run on this computer with all your rights",
    },
    {
      control: "programs in jobs",
      value: jobs ? "on" : "off",
      origin: jobs ? "config.yaml" : "default",
      status: jobs ? "review" : "default",
      note: jobs
        ? "a job that runs alone starts programs also after it read the web (matters on Windows)"
        : "after reading the web a job that runs alone starts none, where a program could send files out",
    },
    {
      control: "REGENT_TERMINAL_BACKEND",
      label: "where commands run",
      value: backend,
      origin: env.REGENT_TERMINAL_BACKEND ? "env" : "default",
      status: "default",
      note: backend === "local" ? "on this computer" : `through ${backend}`,
    },
    httpControl(cfg),
    {
      control: "tool hooks",
      value: hooks.length > 0 ? hooks.join(", ") : "none",
      origin: hooks.length > 0 ? "config.yaml" : "default",
      status: hooks.length > 0 ? "review" : "default",
      note:
        hooks.length > 0
          ? "shell runs at every tool dispatch, outside the approval gate and before it"
          : "no commands of yours run around his tools",
    },
    envControl(
      env,
      "REGENT_VOICE_FULL_CONTROL",
      "calls act without asking",
      "unsafe",
      "a voice call approves every action it asks for",
      "a call asks you like a chat does",
    ),
    handsControl(env, autoConfig || autoEnv),
  ];
}

/** Worst status present — what the command's exit code is built from. */
export function worst(controls: readonly Control[]): Status {
  if (controls.some((c) => c.status === "unsafe")) return "unsafe";
  return controls.some((c) => c.status === "review") ? "review" : "default";
}
