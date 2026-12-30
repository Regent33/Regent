# Regent Setup

Regent Setup is the graphical installer. In one go it installs the engine (`regent-deacon`), the
terminal app (`regent`), the voice server, the chat gateway and the desktop App.

Regent is inside the installer, so the computer doesn't need Rust, Bun or a download from us. Setup
is built with Tauri, Vite and React, and it follows the computer's light or dark setting.

It wears the App's look: the colours, the dotted paper, REGENT, the buttons and the switches come
straight from `../Desktop/app` and `../Desktop/shared`. Change them there, and Setup changes too. What
only Setup has is in `app/setup.css` and `app/ui`.

## Look at the screens

You don't need to compile anything. Run `bun install` once in `src/regent-app/Desktop`, then this in
`src/regent-app/Installer`:

```bash
bun install
bun run dev        # http://localhost:3100
```

The browser shows every screen, with a pretend install. Add one of these to the address:

| Address | What you see |
|---|---|
| `?uninstall` | The uninstall screens |
| `?fail=core`, `?fail=app`, `?fail=wire` | A failure at that step |
| `?existing` | "Regent is already installed" |

The pretend install is in `app/backend.ts`.

## Run the real one

This installs Regent on your computer. Build what it carries first:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/build-payload.ps1   # Windows
```

```bash
sh scripts/build-payload.sh            # Linux
bun run tauri dev                      # the real window and a real install
bun run tauri dev -- -- --uninstall    # the uninstall screens
```

If you skip the first step, Setup stops at `core` and says that nothing is bundled. That is expected.

## Build an installer to share

See [docs/BUILDING.md](docs/BUILDING.md).
