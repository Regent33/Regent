//! What the macOS tier says about itself, and where `sandbox-exec` is. Split
//! from `profile.rs` (file-size rule).

/// What this tier blocks and what it doesn't, for the UI and the model.
pub const MACOS_LIMITS: &str = "This command ran in the macOS sandbox (Seatbelt). It can't \
    write outside the workspace and its temp folder, read the protected paths (keys, browser \
    profiles, Regent's own folders), reach the network except through Regent's allow-only \
    proxy, or ask the Keychain and most other system services for anything. Git config and \
    hooks, editor and tool config and AGENTS.md in the workspace can't be written or made, and \
    a folder that holds one can't be moved or removed. `git init` works where there is no \
    repository yet. A command may run a server, but every program it starts ends with it, so \
    start the server and use it in one command. Connecting to a server on this computer, also \
    to one it started, is asked about: it reaches the person's own services too \
    (`sandbox.local_servers`). Unix sockets work in $TMPDIR only. macOS starts no sandbox inside \
    another: use `swift build --disable-sandbox`, `--no-sandbox` for Chrome and Playwright, \
    `bazel --spawn_strategy=local`, `nix --option sandbox false`. macOS doesn't tell it about \
    changed files in a folder (`fs.watch` says EMFILE): use polling, which is on already for \
    Vite and webpack. `ps` and `pkill -f` find nothing: keep a program's `$!`. It runs as your \
    own user, so it can read everything else your user can, \
    and nothing caps its memory or process count.";

/// Where macOS keeps it; never looked up on `PATH`.
pub const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// Why the tier refuses when `sandbox-exec` is missing, and the fix.
pub const MISSING_HINT: &str = "macOS's sandbox-exec is missing from /usr/bin, and Regent runs \
    every command inside it. It is a part of macOS itself, not of the command-line tools, so \
    something took it away: install macOS again over the one you have (your files stay), or \
    switch the sandbox off for your own sessions in Settings, Safety, or with \
    `regent config set sandbox.enabled false`.";
