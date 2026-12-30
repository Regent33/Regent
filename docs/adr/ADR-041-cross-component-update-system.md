# ADR-041 — Cross-component update notification and staged updates

Status: accepted · 2026-07-24 (Phase 0 implemented; apply phases pending)

**Context:** Regent ships coupled CLI/deacon binaries, a Desktop app, GUI installers,
and source-built gateway/voice components. Versions and protocol constants are copied
across Rust, TypeScript, and Tauri files and have already drifted. In-place replacement
is unsafe on Windows, and unsigned GUI binaries must not update unattended.

**Decision:** publish one compact, additive release manifest after all release assets.
It contains component/protocol versions and per-platform names, sizes, and SHA-256 —
never arbitrary URLs. The deacon performs one cached conditional check per day; CLI,
Desktop, gateway, and voice surfaces consume its additive status/capability response.
One-line installs update into `$REGENT_HOME/versions/<version>` and atomically switch a
stable launcher/current pointer, leaving running versions untouched and rollback-ready.
GUI apps remain installer-driven. Manual updates require verified hashes; opt-in automatic
updates additionally require a detached Ed25519 signature. User data is never replaced.

**Consequences:** rollout is notify-only, then manual one-line updates, then signed opt-in
auto-update. RPC/config/manifest fields stay additive and unknown fields are ignored.
Store-schema bumps require a pre-update backup and explicit rollback policy. macOS GUI
auto-update waits for Developer ID; Windows GUI auto-update waits for active signing.

**Added 2026-12-23, "Download and install" in the App:** the App gets Regent Setup itself,
on a click, and opens it on a second one (`src-tauri/src/update`). The version is the one the
engine's check found; the address, the file name and the allowed servers are built into the
App, and the page can't pass any of them. The hash comes from the `<name>.sha256` beside the
file and is checked after the download and again right before Setup opens. The download runs
through the computer's own curl, because the App has no HTTP or TLS code and one file now and
then doesn't justify adding it; a Linux computer without curl gets the release page. macOS has
no Setup and keeps opening the release page. The checksum shows a damaged or swapped file, not
a changed release: that still waits for signing.

**Added 2026-12-29, signing:** GitHub signs, the owner's choice. An Ed25519 key lies in the
repository's `release` environment, and only the signing step of a release sees it, in a job that
builds nothing (`scripts/release/sign.sh`). It signs the release list (`regent-manifest.json.sig`)
and each Setup's checksum file (`<name>.sha256.sig`). The public halves are built into Regent
(`src/shared/contracts/releaseSigners.json`); `regent update` and the App's "Download and install"
refuse what none of them signed. The checksum file names the Setup with its version, so an older
signed one can't stand in for a newer. With an empty list, as before the first key, both work as
they did and say that nothing was checked. The owner makes and replaces keys with
`scripts/release/new-signing-key.ps1` and keeps the one backup. It protects against files swapped
on the release page, not against somebody who can change the workflow on `main`. The first install,
from the page or with the one-line script, still trusts the checksum alone.

**Added 2026-12-30, a draft first:** the jobs put their files on a draft (`scripts/release/upload.sh`), and a person
publishes it once every file is there and checked. Before, the first job to finish published it.
