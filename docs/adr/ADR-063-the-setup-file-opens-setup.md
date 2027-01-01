# ADR-063: The Setup file opens Setup

**Status:** accepted (the owner, 1 January 2027). Replaces the part of
[ADR-036](ADR-036-installer-elevation-and-setup-discard.md) in which Setup removes its own files.

## Context

The Windows download was two installers in one. Tauri's standard wizard came first. It asked where to put
*Regent Setup*, and only that second program asked where to put Regent.

The owner chose `D:\Program Files\Regent` in the first one. That wizard has no administrator rights, so nothing could be
written there. It still made a shortcut and an entry in Installed apps, both leading to nothing. Regent was never
installed, and the window with the design never appeared, so it looked as if it was missing from GitHub.

## Decision

The download installs nothing itself. `src-tauri/nsis/setup.nsi` unpacks Setup into a temporary folder, opens it, waits
until it is closed, and deletes the folder. There is one window, one question about the folder, and one entry in
Installed apps.

- **It waits for the copy with administrator rights too.** Setup starts itself again to get them, and the first copy
  ends. The starter therefore waits until Windows lets go of the program's file.
- **It clears what the old wizard left,** but only when the program behind that entry is gone.
- **A newer Setup suggests the folder Regent is in.** It suggested the default folder before, which made a second Regent.

## Consequences

- `setup.rs`, which removed the wizard's installation afterwards, is gone.
- Unpacking takes a few seconds, more with a virus scanner that reads every file. A small window shows that it works.
- Somebody who wants Setup without a click can't have it: `/S` only hides the small window.
- GitHub's click-through test opens the file as people do, and installs into a folder below `C:\Program Files` as well.
