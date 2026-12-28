# Regent uninstaller (Windows PowerShell), the mirror image of install.ps1:
#   irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/uninstall.ps1 | iex
# Stops Regent processes, removes %USERPROFILE%\.regent\bin (binaries + shim),
# the user PATH entry and what starts Regent when you sign in. Your data in %USERPROFILE%\.regent (config, keys,
# sessions, memory) is KEPT unless you set $env:REGENT_PURGE = "1" first.
# Idempotent: safe to run twice, or after a partial install.
$ErrorActionPreference = "Continue"

$homeDir = if ($env:REGENT_HOME) { $env:REGENT_HOME } else { Join-Path $env:USERPROFILE ".regent" }
$binDir = if ($env:REGENT_BIN_DIR) { $env:REGENT_BIN_DIR } else { Join-Path $homeDir "bin" }
$purge = ($env:REGENT_PURGE -eq "1") -or ($args -contains "--purge") -or ($args -contains "-Purge")

# Decide whether the persisted REGENT_DEACON_PATH pin belongs to the install we
# are removing (or has gone stale) and should be cleared, or points at a
# *different*, still-valid Regent that must be preserved. Kept pure and
# filesystem-only so the uninstall test can exercise every branch without ever
# touching the real registry:
#   - a pin inside the bin dir we are deleting     -> remove (this install)
#   - a pin whose target no longer exists on disk  -> remove (stale)
#   - a pin resolving to another install's deacon  -> keep (not ours)
function Test-RegentPinRemovable($pin, $binDir) {
  if (-not $pin) { return $false }
  try {
    $expanded = [Environment]::ExpandEnvironmentVariables($pin.Trim('"'))
    $pinNorm = [IO.Path]::GetFullPath($expanded).TrimEnd('\', '/')
    $binNorm = [IO.Path]::GetFullPath($binDir).TrimEnd('\', '/')
    if ($pinNorm.StartsWith("$binNorm\", [StringComparison]::OrdinalIgnoreCase)) { return $true }
    return (-not (Test-Path -LiteralPath $pinNorm -PathType Leaf -ErrorAction Stop))
  } catch { return $true }
}

# Whether a running process belongs to the install being removed, decided from
# its image path alone.
#
# Matching on NAME alone made uninstalling one Regent stop another one's
# daemons: removing a sandbox install under $env:TEMP stopped the
# regent-voice-server of the real install in %LOCALAPPDATA%. Stopping processes
# exists to unlock the files about to be deleted, and only a process running
# FROM this tree can lock them.
#
# An unreadable path counts as ours: it is almost always our own elevated
# process, it may hold a lock, and Stop-Process on somebody else's is refused
# by the OS anyway. Pure and filesystem-only so the tests can drive it.
function Test-RegentProcessOwned($path, $roots) {
  if (-not $path) { return $true }
  try { $full = [IO.Path]::GetFullPath($path) } catch { return $true }
  foreach ($root in $roots) {
    if (-not $root) { continue }
    try { $norm = [IO.Path]::GetFullPath($root).TrimEnd('\', '/') } catch { continue }
    if ($full.StartsWith("$norm\", [StringComparison]::OrdinalIgnoreCase)) { return $true }
  }
  return $false
}

# Whether `$text`, what a sign-in entry runs, starts a program of the install
# being removed. Another install keeps its own, also when both use one home.
function Test-RegentStartsHere([string]$text, $roots) {
  foreach ($root in $roots) {
    if (-not $root) { continue }
    $folder = $root.TrimEnd('\', '/') + '\'
    # A batch file has every percent sign twice.
    foreach ($path in $folder, $folder.Replace('%', '%%')) {
      if ($text.IndexOf($path, [StringComparison]::OrdinalIgnoreCase) -ge 0) { return $true }
    }
  }
  return $false
}

# May this folder go whole? The usual one, and one that was made for Regent
# alone. One that you named (REGENT_HOME, REGENT_BIN_DIR) or that he moved into
# may hold files of yours: there, only what is his goes.
function Test-RegentGoesWhole([string]$dir) {
  $usual = Join-Path $env:USERPROFILE ".regent"
  return ($dir.TrimEnd('\', '/') -eq $usual) -or (Test-Path -LiteralPath (Join-Path $dir ".regent-home"))
}

# What a release puts into its bin folder.
$ownFiles = "regent", "regent.*", "regent-*", "onnxruntime*", "sherpa-onnx*", "cargs*", "DirectML.dll", "msvcp140*", "vcruntime140*", "concrt140*"

# Test seam: source the pure decisions without process or registry side effects.
if ($env:REGENT_TEST_UNINSTALL_LIB_ONLY) { return }

# Setup may have pointed the data elsewhere (.regent\.home).
$dataDir = $homeDir
$pointer = Join-Path $homeDir ".home"
if (Test-Path $pointer) {
  $redirected = (Get-Content $pointer -Raw -ErrorAction SilentlyContinue)
  if ($redirected) { $redirected = $redirected.Trim() }
  if ($redirected) { $dataDir = $redirected }
}

# Your ChatGPT sign-in is in this computer's key store, not in the folder.
$cli = Join-Path $binDir "regent-cli.exe"
if ($purge -and (Test-Path -LiteralPath $cli)) {
  $homeWas = $env:REGENT_HOME
  $env:REGENT_HOME = $dataDir
  try { & $cli providers logout chatgpt 2>$null | Out-Null } catch {}
  if ($homeWas) { $env:REGENT_HOME = $homeWas } else { Remove-Item Env:REGENT_HOME -ErrorAction SilentlyContinue }
}

# 1) Stop the Regent processes OF THIS INSTALL (fine if none are running — also
#    while the app/CLI is mid-run, so the binaries below aren't locked).
#    "Regent" is the desktop app (Regent.exe); it spawns the deacon, so it goes
#    first. Anything running from a different install is left alone.
$ownRoots = @($binDir, $homeDir)
$stopped = @()
foreach ($name in "Regent", "regent-deacon", "regent-gateway", "regent-voice-server", "regent-cli") {
  Get-Process -Name $name -ErrorAction SilentlyContinue | ForEach-Object {
    $path = try { $_.Path } catch { $null }
    if (Test-RegentProcessOwned $path $ownRoots) {
      Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
      Write-Host "-> stopped $name (pid $($_.Id))"
      $stopped += $_
    } else {
      Write-Host "-> left $name (pid $($_.Id)) running - it belongs to another Regent install"
    }
  }
}
# Stop-Process returns before Windows has released the image handle, so the
# delete below raced it: "Access to the path 'regent-deacon.exe' is denied",
# and the script announced "removed" anyway. Wait for the exits we asked for.
if ($stopped.Count -gt 0) {
  $stopped | Wait-Process -Timeout 15 -ErrorAction SilentlyContinue
}
# The gateway's pid file is his; no other one is.
foreach ($d in $homeDir, $dataDir) { Remove-Item -LiteralPath (Join-Path $d "gateway.pid") -Force -ErrorAction SilentlyContinue }

# 2) Remove binaries + shim. Report what ACTUALLY happened: a locked binary
#    (something still running, an antivirus holding the file) left the directory
#    in place while the script printed "removed", so the next thing the user
#    knew was a half-uninstall behaving oddly.
#    `regent update` keeps newer programs in versions.
$left = $false  # something that had to go is still there
$whole = ($binDir.TrimEnd('\', '/') -eq (Join-Path $homeDir "bin")) -and (Test-RegentGoesWhole $homeDir)
foreach ($dir in $binDir, (Join-Path $homeDir "versions")) {
  if (-not (Test-Path $dir)) { continue }
  if ($whole) {
    Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
  } else {
    foreach ($name in $ownFiles) { Get-ChildItem -LiteralPath $dir -Filter $name -File -Force -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue }
    Get-ChildItem -LiteralPath $dir -Directory -ErrorAction SilentlyContinue |
      Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName "regent-cli.exe") } |
      Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    if (-not (Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue)) { Remove-Item -LiteralPath $dir -Force -ErrorAction SilentlyContinue }
  }
  if ((Test-Path $dir) -and -not $whole -and -not (Get-ChildItem -LiteralPath $dir -Filter "regent-*" -ErrorAction SilentlyContinue)) {
    Write-Host "removed Regent from $dir (your other files in it stay)"
  } elseif (Test-Path $dir) {
    Write-Host "could not fully remove $dir - close any running Regent and re-run this script"
    $left = $true
  } else {
    Write-Host "removed $dir"
  }
}

# 3) Remove the user PATH entry the installer added, plus the deacon pin the GUI
#    installer set (REGENT_DEACON_PATH) — harmless if it was never there.
#
#    Read the RAW registry value and write the SAME kind back. The obvious
#    [Environment]::GetEnvironmentVariable('Path','User') EXPANDS every %VAR% and
#    SetEnvironmentVariable stores REG_SZ, which bakes those %VAR% into today's
#    value and permanently downgrades the key from REG_EXPAND_SZ so later ones
#    stop expanding too. Uninstalling Regent is no excuse to damage someone's
#    PATH. Mirrors Add-UserPath in install.ps1.
$key = Get-Item 'HKCU:\Environment'
$raw = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
$pathChanged = $false
if ($raw) {
  $kind = try { $key.GetValueKind('Path') } catch { 'ExpandString' }
  $newPath = ($raw -split ';' | Where-Object { $_ -and $_ -ne $binDir }) -join ';'
  if ($newPath -ne $raw) {
    Set-ItemProperty 'HKCU:\Environment' -Name Path -Value $newPath -Type $kind
    Write-Host "removed $binDir from your user PATH"
    $pathChanged = $true
  }
}
$pin = $key.GetValue('REGENT_DEACON_PATH', $null, 'DoNotExpandEnvironmentNames')
if (Test-RegentPinRemovable $pin $binDir) {
  Remove-ItemProperty 'HKCU:\Environment' -Name 'REGENT_DEACON_PATH' -ErrorAction SilentlyContinue
  Write-Host "removed the REGENT_DEACON_PATH pin (this install, or its target is gone)"
  $pathChanged = $true
} elseif ($pin) {
  Write-Host "kept REGENT_DEACON_PATH - it points at a different Regent install"
}

# A raw registry write does not broadcast WM_SETTINGCHANGE, so without this
# Explorer keeps handing new shells its cached environment until the next
# sign-out. Mirrors install.ps1. (SMTO_ABORTIFHUNG, 5s: a hung window must not
# hang the uninstall.)
if ($pathChanged) {
  if (-not ('Regent.Env' -as [type])) {
    Add-Type -Namespace Regent -Name Env -MemberDefinition @'
[DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Auto)]
public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam,
  string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
'@
  }
  $out = [UIntPtr]::Zero
  [void][Regent.Env]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero,
    'Environment', 2, 5000, [ref]$out)
}

# What starts Regent when you sign in: the file `regent gateway enable` made, and
# the task of `regent cron autostart`. Left behind, they start nothing, forever.
$startup = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Startup"
Get-ChildItem -Path $startup -Filter "regent-gateway*.cmd" -ErrorAction SilentlyContinue | ForEach-Object {
  if (-not (Test-RegentStartsHere (Get-Content -LiteralPath $_.FullName -Raw -Encoding UTF8) $ownRoots)) { return }
  Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
  if (Test-Path -LiteralPath $_.FullName) {
    Write-Host "could not remove $($_.FullName)"
    $left = $true
  } else { Write-Host "removed $($_.FullName) (it started the gateway when you signed in)" }
}
$task = Get-ScheduledTask -TaskName "RegentDeacon" -ErrorAction SilentlyContinue
$runs = @($task.Actions | ForEach-Object { "`"$("$($_.Execute)".Trim('"'))`" $($_.Arguments)" }) -join "`n"
if ($task -and (Test-RegentStartsHere $runs $ownRoots)) {
  Unregister-ScheduledTask -InputObject $task -Confirm:$false -ErrorAction SilentlyContinue
  if (Get-ScheduledTask -TaskName "RegentDeacon" -ErrorAction SilentlyContinue) {
    Write-Host "could not remove the scheduled task RegentDeacon"
    $left = $true
  } else { Write-Host "removed the scheduled task RegentDeacon (it ran your scheduled jobs)" }
}

# 4) Data: keep by default, delete on purge (includes .regent\src).
if ($purge) {
  foreach ($d in @($homeDir, $dataDir) | Select-Object -Unique) {
    if ((Test-Path -LiteralPath $d) -and -not (Test-RegentGoesWhole $d)) {
      Write-Host "kept ${d}: it may hold files of yours. Regent's config, keys, chats and memory are in it; delete them by hand."
      $left = $true
      continue
    }
    if (Test-Path -LiteralPath $d) {
      Remove-Item -Recurse -Force -LiteralPath $d
      if (Test-Path -LiteralPath $d) {
        Write-Host "could not fully remove $d"
        $left = $true
      } else { Write-Host "purged $d (config, keys, sessions, memory, source checkout)" }
    }
  }
  Write-Host "  Connectors you signed in to are still in Windows Credential Manager, under `"Regent.MCP`". Remove them there if you had any."
} elseif (Test-Path $dataDir) {
  Write-Host "kept your data at $dataDir (config, keys, sessions, memory)."
  Write-Host "  to delete it too: `$env:REGENT_PURGE = '1'; then re-run this script"
}

# The separate Regents (`regent space`) are at one fixed place, beside the
# usual home. Another home, such as a test's, must never take them along.
$profiles = Join-Path $env:USERPROFILE ".regent-profiles"
$names = @(Get-ChildItem -LiteralPath $profiles -Directory -ErrorAction SilentlyContinue | ForEach-Object { $_.Name }) -join ", "
if ($names -and $purge -and ($homeDir.TrimEnd('\', '/') -eq (Join-Path $env:USERPROFILE ".regent"))) {
  Write-Host "purging your separate Regents too, with their keys and chats: $names"
  Remove-Item -Recurse -Force -LiteralPath $profiles
  if (Test-Path -LiteralPath $profiles) {
    Write-Host "could not fully remove $profiles"
    $left = $true
  } else { Write-Host "purged $profiles" }
} elseif ($names) { Write-Host "kept your separate Regents in ${profiles}: $names" }

if ($left) {
  Write-Host "Regent is not completely gone: what is named above is still there."
  # Only a script file may end like this: `irm | iex` would close the window.
  if ($PSCommandPath) { exit 1 }
} else { Write-Host "Regent uninstalled" }
