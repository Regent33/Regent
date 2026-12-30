# Regent Desktop installer (Windows) — builds the app AND everything it needs.
#   irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install-desktop.ps1 | iex
# The desktop app is experimental and source-built: it needs the regent-deacon
# agent core (built here into ~/.regent/bin) plus a native Windows installer
# produced by Tauri. It clones the source to ~/.regent/src. Started as a file from
# a checkout (scripts\install-desktop.ps1) it builds that one, and with
# -Source <folder> the one you name.
# Toolchains are checked (with install URLs), never silently installed.
$ErrorActionPreference = "Stop"

$repo   = if ($env:REGENT_REPO)     { $env:REGENT_REPO }     else { "Regent33/Regent" }
$binDir = if ($env:REGENT_BIN_DIR)  { $env:REGENT_BIN_DIR }  else { Join-Path $env:USERPROFILE ".regent\bin" }
$srcDir = if ($env:REGENT_SRC_DIR)  { $env:REGENT_SRC_DIR }  else { Join-Path $env:USERPROFILE ".regent\src" }

function Need($cmd, $url) {
  if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) {
    Write-Host "missing prerequisite: $cmd  -> $url" -ForegroundColor Red
    exit 1
  }
}
# The tauri build itself needs cargo (Rust shell) + bun (frontend); the deacon
# is provisioned by the main installer below.
Write-Host "-> checking prerequisites..." -ForegroundColor Cyan
Need git   "https://git-scm.com"
Need cargo "https://rustup.rs"
Need bun   "https://bun.sh"

# The source: the folder you name, the checkout this file lies in, else a clone.
# Never the folder you happen to stand in. What is built here runs with all your
# rights, and a stranger's project can look like Regent's.
function Test-RepoRoot($d) { Test-Path -LiteralPath (Join-Path $d "src\regent-app\Desktop\src-tauri\tauri.conf.json") }
$root = $null
$named = [Array]::FindIndex([object[]]$args, [Predicate[object]]{ param($a) "$a" -match '^--?source$' })
if ($named -ge 0) {
  $root = if ($named + 1 -lt $args.Count) { "$($args[$named + 1])" } else { "" }
  if (-not $root -or -not (Test-RepoRoot $root)) { Write-Host "-Source needs a folder with Regent's source; this is none: $root" -ForegroundColor Red; exit 1 }
  $root = (Resolve-Path -LiteralPath $root).Path
} elseif ($PSCommandPath -and (Split-Path $PSCommandPath -Leaf) -eq "install-desktop.ps1") {
  # Piped into iex there is no such file.
  $own = Split-Path (Split-Path $PSCommandPath -Parent) -Parent
  if ($own -and (Test-RepoRoot $own)) { $root = $own }
}
if (-not $root) {
  Write-Host "-> cloning $repo -> $srcDir" -ForegroundColor Cyan
  if (Test-Path (Join-Path $srcDir ".git")) { git -C $srcDir pull --ff-only }
  else { git clone --depth 1 "https://github.com/$repo" $srcDir }
  $root = $srcDir
}
Write-Host "   source: $root"

# 1) Agent core — the app spawns this; without it the app opens but can't chat.
#    Delegate to the canonical installer (release-first, source fallback) rather
#    than duplicating its build logic here; skip if already installed.
$deaconPath = Join-Path $binDir "regent-deacon.exe"
if (Test-Path $deaconPath) {
  Write-Host "-> deacon already installed: $deaconPath" -ForegroundColor Cyan
} else {
  Write-Host "-> provisioning the agent core via the main installer..." -ForegroundColor Cyan
  & (Join-Path $root "scripts\install.ps1")
}
if (-not (Test-Path $deaconPath)) { Write-Host "deacon not found after install: $deaconPath" -ForegroundColor Red; exit 1 }

# The installed app lives outside the repo, so target/ discovery won't reach the
# deacon and GUI PATH may not include binDir — pin it explicitly (User env is
# inherited by GUI processes on Windows). This is the reliable seam.
[Environment]::SetEnvironmentVariable("REGENT_DEACON_PATH", $deaconPath, "User")
$env:REGENT_DEACON_PATH = $deaconPath
Write-Host "   set REGENT_DEACON_PATH (user) -> $deaconPath"

# 2) Desktop bundle — bun install, then Tauri build (frontend + native installer).
$desktop = Join-Path $root "src\regent-app\Desktop"
Write-Host "-> building the desktop app (this takes a few minutes)..." -ForegroundColor Cyan
Push-Location $desktop
try {
  bun install --frozen-lockfile
  bun run tauri build
} finally { Pop-Location }

# 3) Find the native installer Tauri produced and hand it to the user.
$bundle = Join-Path $desktop "src-tauri\target\release\bundle"
$installer = Get-ChildItem -Path $bundle -Recurse -Include *.exe, *.msi -ErrorAction SilentlyContinue |
  Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $installer) {
  Write-Host "build finished but no installer was found under $bundle" -ForegroundColor Yellow
  Write-Host "the built app is under $desktop\src-tauri\target\release\ — run Regent.exe directly."
  exit 0
}
Write-Host ""
Write-Host "Regent Desktop built:" -ForegroundColor Green
Write-Host "  $($installer.FullName)"
Write-Host "  deacon: $deaconPath (REGENT_DEACON_PATH set)"
if ($args -contains "--run" -or $args -contains "-Run") {
  Write-Host "-> launching the installer..."
  Start-Process $installer.FullName          # normal Windows install dialog — you confirm
} else {
  Write-Host "Run it to install:  Start-Process `"$($installer.FullName)`"   (or add --run)"
}
