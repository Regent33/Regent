"""Every program Regent starts goes through one way that the project can't change.

Regent stands in the folder the agent works in, and starts programs of its own
outside the sandbox. By a bare name, or in that folder, a `git.cmd`, a
`yt_dlp.py` or a `bunfig.toml` lying there ran with the owner's full rights
(blind review, 2026-12-28). The way: `regent_kernel::helper` in the engine,
`shared/infrastructure/helper.ts` in the terminal app.

A new start that goes around it fails here. Use the way, or add the file below
with how many starts it has and why each is safe.
"""

import json
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).parents[2]
SRC = ROOT / "src"

RUST = re.compile(r"\bCommand(?:Builder)?::new\(")
MOD_TESTS = re.compile(r"\n#\[cfg\(.*\btest\b.*\n(?:#.*\n)*mod \w+ \{")
RUST_ALLOWED = {
    "crates/regent-kernel/src/helper.rs": 1,  # the way itself
    # The owner's own terminal: opens in the project, its shell by full path.
    "crates/regent-deacon/src/application/pty/mod.rs": 1,
    # Regent's own programs, from beside this one. Their folder is their work.
    "crates/regent-deacon/src/infra/gateway_process/launch.rs": 1,
    "crates/regent-voice-server/src/infra/spawn.rs": 1,
    "regent-app/Desktop/src-tauri/src/deacon/spawn.rs": 1,
    # Full paths: an MCP program the owner added (in its own folder), a tool of
    # macOS.
    "crates/regent-tools/src/infra/connectors/wire.rs": 1,
    "crates/regent-voice-server/src/infra/memory.rs": 1,
    # A protocol library Regent uses over the network, never to start one.
    "crates/regent-orchustr-core/or-mcp/src/infra/stdio_transport.rs": 1,
    # The sandbox itself, and what runs inside it. `index.rs`: git by its full
    # path on macOS and Linux, where this crate leaves the kernel's helper out.
    "crates/regent-sandbox/src/infra/nested/index.rs": 1,
    "crates/regent-sandbox/src/infra/linux/bubblewrap.rs": 1,
    "crates/regent-sandbox/src/infra/linux/setup.rs": 1,
    "crates/regent-sandbox/src/infra/macos/seatbelt.rs": 1,
    "crates/regent-sandbox/src/bin/regent-guest/boot.rs": 2,
    "crates/regent-sandbox/src/bin/regent-guest/commands.rs": 1,
    "crates/regent-sandbox/src/bin/regent-sandbox-bridge.rs": 1,
    # The App: the voice server, and the system's own tools by full path
    # (`system.rs`); the checked download of a new Setup.
    "regent-app/Desktop/src-tauri/src/voice.rs": 3,
    "regent-app/Desktop/src-tauri/src/update/curl.rs": 1,
    "regent-app/Desktop/src-tauri/src/update/setup.rs": 1,
    # Setup: Windows' tools by full path (`windows_program`). It never stands
    # in a project.
    "regent-app/Installer/src-tauri/src/elevate.rs": 1,
    "regent-app/Installer/src-tauri/src/install.rs": 2,
    "regent-app/Installer/src-tauri/src/launch.rs": 2,
    "regent-app/Installer/src-tauri/src/flow.rs": 1,
    "regent-app/Installer/src-tauri/src/uninstall.rs": 3,
    "regent-app/Installer/src-tauri/src/wire.rs": 1,
    "regent-app/Installer/src-tauri/src/wire/uninstall.rs": 4,
}

# Node's and Bun's ways to start one, called or handed on, unless the call has
# `program(..)` first.
CLI = re.compile(
    r"(?:(?<![.\w-])|\bBun\.)(?:spawn|exec|execFile)(?:Sync)?(?:\((?!program\()|(?=[,)]))|\bBun\.\$"
)
CLI_USES = re.compile(r"node:child_process|Bun\.(?:spawn|\$)")
CLI_ALLOWED = {
    # git, by `program(..)`.
    "chat/data/refs.ts": 1,
    # The owner's editor, from a shell in the helpers' folder.
    "infrastructure/helper.ts": 1,
    # This program again.
    "chat/presentation/runChatCommand.ts": 1,
    # Regent's own programs by full path (`locate.ts`, `voiceBackend.ts`).
    "inspect/cli/deaconConfig.ts": 1,
    "mcp/cli/mcpCommand.ts": 1,
    "update/data/programs.ts": 1,
    "voice/cli/voiceServe.ts": 1,
    "infrastructure/deacon/spawn.ts": 1,
    "infrastructure/storage/keyLock.ts": 1,
    # An installed browser by full path, for the engine's renderer, which runs
    # in the helpers' folder.
    "documents/runtime/browser.ts": 1,
}


def rust():
    for top in ("crates", "regent-app"):
        for file in sorted((SRC / top).glob("**/src/**/*.rs")):
            name = file.relative_to(SRC).as_posix()
            if "test" in name or "/target/" in name:
                continue
            code = MOD_TESTS.split(file.read_text("utf-8"))[0]
            if found := len(RUST.findall(code)):
                yield name, found


def cli():
    for file in sorted((SRC / "regent-cli" / "src").glob("**/*.ts*")):
        code = file.read_text("utf-8")
        if ".test." in file.name or file.name in ("fakeRegent.ts", "setupHarness.ts"):
            continue
        if CLI_USES.search(code):
            code = re.sub(r"^\s*(?://|\*|/\*|import ).*$", "", code, flags=re.M)
            if found := len(CLI.findall(code)):
                yield file.relative_to(SRC / "regent-cli" / "src").as_posix(), found


class Helpers(unittest.TestCase):
    maxDiff = None

    def test_every_start_in_rust_goes_the_one_way(self):
        self.assertEqual(RUST_ALLOWED, dict(rust()))

    def test_every_start_in_the_terminal_app_goes_the_one_way(self):
        found = {name.split("/", 1)[1]: n for name, n in cli()}
        self.assertEqual(CLI_ALLOWED, found)

    def test_the_compiled_terminal_app_reads_no_settings_where_it_stands(self):
        package = json.loads((SRC / "regent-cli" / "package.json").read_text("utf-8"))
        for name in ("bunfig", "dotenv", "tsconfig", "package-json"):
            self.assertIn(f"--no-compile-autoload-{name} ", package["scripts"]["compile"])
        # One recipe: every script and workflow says `bun run compile`.
        for folder in (ROOT / "scripts", ROOT / ".github"):
            for file in folder.glob("**/*"):
                if file.suffix in (".sh", ".ps1", ".yml", ".ts", ".py") and file != pathlib.Path(__file__):
                    self.assertNotIn("build --compile", file.read_text("utf-8"), file)


if __name__ == "__main__":
    unittest.main()
