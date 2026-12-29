# Connection and task recovery

Read this guide only for an observed command, timeout or provider blocker. Keep
the user's target and question in view. Explain what prevented the operation and
the next useful step; after repair, continue the investigation.

On Regent, REA is the `rea` CLI called through `terminal`. Follow the installed
CLI's help rather than assuming this skill and the installed release expose the
same arguments.

## Choose the remedy from the observed failure

| Observation | Meaning and next step |
|---|---|
| `rea` not found | Call `setup_rea` (it asks the user first). If Node.js or npm is missing, `setup_rea` says so: tell the user; do not install them yourself. |
| `rea` found but fails to start, or Node is incompatible | Inspect the actual shell PATH and runtime with `command -v rea`, `command -v node`, `node --version`, `rea --version`. Use the CLI path `setup_rea` returned. |
| A provider is missing (Ghidra, Hopper, JADX, Java, ...) | Only tasks that need it are blocked. Static JavaScript inspection needs neither Hopper nor Ghidra; Android analysis has separate bring-your-own JADX/Java prerequisites. Use supported evidence for the rest and name the unavailable evidence. |
| `terminal` timed out with no REA output | The shell call's deadline expired. It does not show that REA finished or released its resources. Do not repeat the unchanged call; see below. |
| `provider_timeout`, `resource_constraint`, `cleanup_incomplete`, `configuration_invalid`, `invalid_request` | Follow the recovery ladder below. |

Do not substitute another target. Label observations from ordinary shell tools
as such; only actual REA output supplies REA Evidence.

## Distinguish shell and server deadlines

A `terminal` timeout with no REA result means the shell call's deadline expired
before a result arrived. It does not establish that REA finished, canceled
successfully, or released all resources. Do not repeat the unchanged analysis.
Never invent a missing Evidence reference.

A returned REA `provider_timeout` instead means the **server/provider** reached
its deadline. Follow its `remediation.action`, reuse accessible partial Evidence,
and resolve reported incomplete cleanup before retrying. Change a request
field or a `REA_*` setting only when the returned remediation explicitly
recommends that change. Restart REA when that text says the value is read at
startup. A mention that a control does not raise the deadline is not a
recommendation to change it. Do not invent a setting the remediation does not
name. Raising only the client deadline does not change
this server budget. For static JavaScript,
`analysis_timeout_ms` (CLI `rea analyze-javascript-application <path>
--analysis-timeout-ms <milliseconds>`) controls each source's
startup, analysis and transfer deadline in **milliseconds**. Increase that
budget or reduce semantic work / select exact inventoried `source_paths` when
the task permits. Omit `source_paths` for all sources; `[]` is invalid.
`detail: "summary"` reduces delivery, not analysis work. A per-source budget
does not bound the elapsed time for an entire multi-source application.
Partial-Evidence inspection can avoid recomputation; an unavailable reader is
not itself a reason to block a corrected static-analysis retry.
The shorthand `rea analyze <path>` does not expose this timeout flag; use the
explicit JavaScript command when changing that budget.

For invalid arguments, use the connected tool's current input schema, or the
installed CLI's command help. Refresh the catalog if stale; do not guess fields
from an older skill or return the entire catalog to repair one field. Correct
all reported fields before retrying.

## Recovery ladder

Follow the returned remediation. Change a request field or a `REA_*` setting
only when that text explicitly recommends the change. Restart REA when it says
the value is read at startup. A mention that a control does not raise a limit
is not a recommendation to change it. Do not invent a setting. Host memory and
`NODE_OPTIONS` do not raise a REA admission unless that remediation says so.

- `cleanup_incomplete`, or retained cleanup owners in the error details: retry
  that exact cleanup owner. Do not start new work that needs those resources
  until that owner confirms release. Repeating the original call is not that
  retry.
- Capacity, when the result is `resource_constraint` and `retryable` is true:
  wait for the active admission to finish, then retry within the reported
  limits.
- `configuration_invalid`: correct the named setting in the environment the
  `rea` command runs in, then run the command again.
- `invalid_request`: correct the reported fields from the installed CLI's
  command help. Do not repeat the unchanged call.

## Continue through an installed CLI

Check the command environment only if the launcher fails:

```bash
command -v rea
command -v node
node --version
rea --version
```

Use the public launcher at its known installation path with a supported existing
Node on PATH when the child shell loses a prefix installation. Avoid internal
`dist/cli.js` entrypoints or global toolchain changes. MCP may have its own valid
launcher even when a shell cannot resolve `rea`.

For a user-supplied JavaScript tree or ASAR, select output files in the authorized
workspace and save complete Evidence before reading a view:

```bash
rea analyze-javascript-application /absolute/path/to/app --json > app-evidence.json
jq -c '{source: {kind: "inline", evidence: .}, view: {kind: "summary"}}' app-evidence.json > app-view.json
rea inspect-analysis-view app-view.json
```

These commands do not register MCP or install an analysis engine. CLI JavaScript
JSON is complete and can be very large; redirect it rather than loading it into
context. Use an existing JSON processor if `jq` is absent, without installing
one just for this recipe. Inspect a module page or item using the same inline
source and the [JavaScript recipes](javascript-applications.md). Preserve graph
coverage, limitations and unknowns. Native CLI analysis still requires its
selected engine, and all CLI operations retain the host's execution permissions.
