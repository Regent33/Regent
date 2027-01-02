# Building Regent Setup

This page is for people who build the installer. It covers the build, what gets installed where,
uninstalling, and code signing.

## How it works

```mermaid
flowchart LR
    engine["Engine, CLI, voice server, gateway"] --> archive["One archive"]
    archive --> payload["src-tauri/payload/"]
    app["Desktop App"] --> payload
    script["install.sh (not on Windows)"] --> payload
    payload --> setup["Regent Setup"]
    setup --> pc["Your computer"]
```

Setup installs in three steps and shows a live log:

| Step | What happens |
|---|---|
| `core` | Unpacks the programs into `bin` and adds `regent` to your PATH if you ticked that. On Windows Setup does it itself ([ADR-068](../../../../docs/adr/ADR-068-setup-works-without-a-script.md)), elsewhere the script of the one-line install does, with the bundled archive. |
| `app` | Copies the desktop App into `app` |
| `wire` | Tells the App where the engine is, and adds the menu entry and the uninstaller. The desktop shortcut is optional. If it can't be made, the install still succeeds. |

## Build it

You need Rust and Bun. Build on the system you're building for.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-setup.ps1   # Windows
```

```sh
sh scripts/build-setup.sh   # Linux
```

The first build takes a while, because it makes release builds of everything. To skip that when you
only change Setup, add `-SkipPayload` on Windows, or set `SKIP_PAYLOAD=1` on Linux. Setup borrows its
look from the App, so `src/regent-app/Desktop` needs its `bun install` too. The full build does that
for you.

You can also do the two halves yourself:

```sh
sh scripts/build-payload.sh   # or scripts/build-payload.ps1 on Windows
bun install
bun run tauri build
```

`build-payload` can skip a part too: `-SkipCore` and `-SkipApp`, or `SKIP_CORE=1` and `SKIP_APP=1`.

| System | Result in `src-tauri/target/release/bundle/` |
|---|---|
| Windows | `nsis/Regent Setup_<version>_x64-setup.exe` |
| Linux | `appimage/Regent Setup_<version>_amd64.AppImage` |

**macOS has never been tried.** `build-payload.sh` copies the Mac names of the speech libraries too,
but nobody has built Setup on a Mac yet. There, use the one-line install.

### On GitHub

`.github/workflows/installer.yml` builds the Windows and Linux installers for every version tag. It
also tests the installer crate, records where each file came from, and uploads the installer with its
SHA-256. You can start it by hand too.

## What goes where

| | Windows | Linux |
|---|---|---|
| Default folder | `%LOCALAPPDATA%\Programs\Regent` | `~/.local/share/Regent` |
| Programs | `bin\` | `bin/`, and a link in `~/.local/bin/regent` |
| Desktop App | `app\Regent.exe` | `app/Regent` |
| Menu entry | Start Menu | A `.desktop` file |
| How the App finds the engine | Your user variable `REGENT_DEACON_PATH` | The same variable, inside the `.desktop` file |

On Windows, `bin` also holds the speech libraries and Microsoft's Visual C++ runtime files. Without
those files the engine wouldn't start on a new computer.

Your chats, settings and keys are in `~/.regent`. Setup never touches that folder, also when you
uninstall.

### The file people download on Windows

It installs nothing itself. `src-tauri/nsis/setup.nsi` unpacks Setup into a temporary folder, opens it, and deletes the folder
once Setup is closed ([ADR-063](../../../../docs/adr/ADR-063-the-setup-file-opens-setup.md)).

### The administrator question on Windows

Setup asks for administrator rights when it starts, so you can pick any folder, such as
`D:\Program Files\Regent`. You can say no. The default folder doesn't need them.

The install is still for one person. If you type the password of another administrator, Regent is
installed for that account. [ADR-036](../../../../docs/adr/ADR-036-installer-elevation-and-setup-discard.md)
explains why Setup asks by itself instead of using a Windows manifest.

## Uninstall

- **Windows.** Use Installed apps. Setup leaves a copy of itself called `uninstall.exe`, and the
  file name tells it to show the uninstall screens.
- **Linux.** Run Setup again. It finds the installed Regent and offers to remove it, or to install
  over it in the same folder. Without the AppImage, run `uninstall.sh` in the install folder.

## Sign it

An unsigned installer works, but Windows warns that the publisher is unknown. `build-setup.ps1` signs
when you set one of these, and prints a warning when you set neither:

```powershell
# A certificate installed in Windows: its SHA-1 thumbprint
$env:REGENT_SIGN_THUMBPRINT = "<THUMBPRINT>"

# Or your own sign command. %1 is the file.
$env:REGENT_SIGN_COMMAND = "trusted-signing-cli -e https://eus.codesigning.azure.net -a <account> -c <profile> %1"
```

The uninstaller is a copy of the installer, so it is signed too. `tauri.conf.json` sets SHA-256 and a
timestamp server.

The GitHub workflow has a step for SignPath, a signing service. It stays off until the repository has
`SIGNPATH_API_TOKEN` and `SIGNPATH_ORGANIZATION_ID`. The Linux AppImage isn't signed.

A signature shows who made the file. SmartScreen can still warn until enough people have installed
it.

## Good to know

- **Keep `src-tauri/payload/README.md`.** The build fails if that folder is empty.
- **Setup isn't part of the main Cargo workspace.** Test it from its own folder: run `cargo test` in
  `src-tauri`.
- **The App goes in as a plain program,** without an installer of its own.
- **WebView2.** Setup carries Microsoft's small installer for it. A Windows computer without WebView2
  needs internet once to get it.
- **AppImage.** It needs FUSE. Without it, run
  `./"Regent Setup"*.AppImage --appimage-extract-and-run`.
