# Desktop App

The App lives in [`src/regent-app/Desktop/`](../../src/regent-app/Desktop/). Its screens are React, built
with Vite. Its window is Tauri, a small Rust program that shows web pages with the browser your system
already has.

If you only want the App, install it with Regent Setup from the
[releases page](https://github.com/Regent33/Regent/releases). Setup exists for Windows and Linux. On a Mac
you have to build the App yourself.

## Run it while you work on it

Build the engine once, from the repository root. Butler calls also need the voice server.

```bash
cargo build --release -p regent-deacon
cargo build --release -p regent-voice-server
```

Then start the App:

```bash
cd src/regent-app/Desktop
bun install
bun run tauri dev
```

The page updates as you save. A change in the Rust part restarts the window.

On Linux, Tauri needs some system packages first: webkit2gtk-4.1, GTK 3, librsvg2,
libayatana-appindicator3 and the usual build tools.

The page is served on port 3000. If that port is taken, Vite stops instead of picking another one, because
the window looks for it there.

## Check your work

```bash
bun run typecheck
bun test
bun run build               # types again, then the finished web part, in out/
```

The Rust part has its own tests. Run `cargo test` in `src/regent-app/Desktop/src-tauri/`. CI doesn't run
those, so run them yourself when you change that folder.

## How the App talks to the engine

```mermaid
flowchart LR
    Page["React page"] -->|deacon_request| Shell["Tauri window"]
    Shell -->|"JSON lines"| Engine["regent-deacon"]
    Engine -->|"answers and events"| Shell
    Shell -->|deacon-event| Page
    Page -->|"HTTP on port 8000"| Voice["Voice server"]
```

- For anything about chats, files, settings or models, the page asks the engine through one command called
  `deacon_request`. The code is in `shared/infrastructure/rpc/client.ts`.
- While Regent answers, the engine sends events, such as the next few words. The window passes them on as
  `deacon-event`. Each one names its session, so a background job can't write into the chat you have open.
- If the engine stops, the next request starts it again. Closing the App stops it.
- Calls are different: the page talks to the voice server directly, on `127.0.0.1:8000`. The App starts
  that server when needed and leaves it running when it closes.

## Folders

```text
src/regent-app/Desktop/
  app/          the start of the app, the styles and the shell
  features/     chat, butler, regent-create, graph, settings, workspace and more
  shared/ui/    buttons, lists, dialogs, icons
  shared/i18n/  every word the App shows
  src-tauri/    the window, in Rust: engine, voice server, updates, screen pointer
```

How it should look and move is in the [design system](../architecture-design/design-system.md).

## Build an installer for yourself

```powershell
scripts\install-desktop.ps1            # Windows. Add --run to open the installer it made
```

```bash
sh scripts/install-desktop.sh          # macOS and Linux
```

The script needs git, cargo and bun, and tells you where to get them. It then:

1. installs the engine into `~/.regent/bin`, if it isn't there yet
2. saves `REGENT_DEACON_PATH`, so the App always finds that engine
3. builds the App and prints where the installer is: `.exe` or `.msi` on Windows, `.dmg` on macOS, `.deb`
   or `.AppImage` on Linux

It builds the checkout it lies in, or the folder you name (`-Source <folder>` on Windows,
`--source <folder>` elsewhere). You can also run it without a checkout. It then downloads the source to
`~/.regent/src`, whatever folder you are in.

To build Regent Setup, which installs everything at once, see
[Building Regent Setup](../../src/regent-app/Installer/docs/BUILDING.md).
