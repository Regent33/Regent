# Regent one-line installer (Windows PowerShell):
#   irm https://raw.githubusercontent.com/Regent33/Regent/main/scripts/install.ps1 | iex
# Downloads the latest GitHub release into %USERPROFILE%\.regent\bin and puts
# `regent` on your PATH. Override the repo with $env:REGENT_REPO = "owner/repo".
#
# All of it is one function: with `irm | iex` this runs in the person's own
# window, where a bare `exit` closes that window and every setting made stays.
function Install-Regent {
  $ErrorActionPreference = "Stop"
  $ProgressPreference = "SilentlyContinue"  # Get-File counts instead

  $repo = if ($env:REGENT_REPO) { $env:REGENT_REPO } else { "Regent33/Regent" }
  $homeDir = if ($env:REGENT_HOME) { $env:REGENT_HOME } else { Join-Path $env:USERPROFILE ".regent" }
  $binDir = if ($env:REGENT_BIN_DIR) { $env:REGENT_BIN_DIR } else { Join-Path $homeDir "bin" }

  # Is a person here to answer? Not for the GUI installer's offline copy, a caller
  # that opted out, or a window nobody types in (CI must not wait on a question).
  function Test-Person {
    if ($env:REGENT_LOCAL_ARCHIVE -or $env:REGENT_NO_LAUNCH -or -not [Environment]::UserInteractive) { return $false }
    try { return -not [Console]::IsInputRedirected } catch { return $true }
  }

  # A download with the megabytes that arrived. Invoke-WebRequest's own bar makes
  # it far slower in Windows PowerShell (100 MB: 46 s instead of 0.3 s, measured
  # 2026-12-27), so a second thread looks at the file while it grows.
  function Get-File($url, $file) {
    $counter = $null
    if (-not [Console]::IsOutputRedirected) {
      $counter = [PowerShell]::Create().AddScript({
        param($file)
        while ($true) {
          Start-Sleep -Milliseconds 500
          try { [Console]::Write("`r   {0:n0} MB " -f ((Get-Item -LiteralPath $file).Length / 1MB)) } catch { }
        }
      }).AddArgument($file)
      [void]$counter.BeginInvoke()
    }
    try { Invoke-WebRequest -Uri $url -OutFile $file -UseBasicParsing }
    finally { if ($counter) { $counter.Stop(); $counter.Dispose(); Write-Host "" } }
  }

  # The files of a program that runs can't be replaced. What has a window, the person
  # closes. The voice and messaging have none: with -End they end here, until the App opens.
  function Assert-NotRunning($dir, [switch]$End) {
    $own = [IO.Path]::GetFullPath($dir).TrimEnd('\') + '\'
    $busy = { Get-Process regent-cli, regent-deacon, regent-gateway, regent-voice-server -EA SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($own, [StringComparison]::OrdinalIgnoreCase) } }
    foreach ($p in @(& $busy)) {
      $by = (Get-CimInstance Win32_Process -Filter "ProcessId=$($p.Id)").ParentProcessId
      $names = @($p.Name) + @(Get-Process | Where-Object { $_.Id -eq $by } | ForEach-Object { $_.Name })
      if ($names | Where-Object { $_ -in 'regent-cli', 'regent-desktop', 'Regent' }) { throw "Regent is open. Close the App and his terminal windows, then run this again. Nothing was changed." }
    }
    if ($End) { & $busy | Where-Object { $_.Name -ne 'regent-deacon' } | Stop-Process -Force } else { return }
    for ($i = 0; $i -lt 50 -and (& $busy); $i++) { Start-Sleep -Milliseconds 500 }  # the engine first writes down what it learned
    & $busy | Stop-Process -Force -PassThru | Wait-Process -Timeout 5
  }

  # Literal, overwrite-safe extraction with zip-slip rejection.
  function Expand-Zip($zip, $dest) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $root = [IO.Path]::GetFullPath($dest).TrimEnd('\') + '\'
    $archive = [System.IO.Compression.ZipFile]::OpenRead($zip)
    try {
      foreach ($entry in $archive.Entries) {
        if (-not $entry.Name) { continue }  # directory marker
        $out = [IO.Path]::GetFullPath((Join-Path $dest $entry.FullName))
        if (-not $out.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
          throw "archive entry escapes install directory: $($entry.FullName)"
        }
        $parent = Split-Path -Parent $out
        if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force $parent | Out-Null }
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $out, $true)
      }
    } finally { $archive.Dispose() }
  }

  # Puts the new folder in place of the old one, all of it or nothing.
  function Switch-Folder($fresh, $dir) {
    $old = "$dir.before-$PID"
    $had = Test-Path -LiteralPath $dir
    if ($had) {
      try { Move-Item -LiteralPath $dir -Destination $old }
      catch { throw "$dir is in use. Close the programs and terminals that use it, then run this again. Nothing was changed." }
    }
    try { Move-Item -LiteralPath $fresh -Destination $dir }
    catch { if ($had) { Move-Item -LiteralPath $old -Destination $dir }; throw }
    if (-not $had) { return }
    try {
      # Not part of a release, so it stays: ffmpeg, and anything of yours.
      Get-ChildItem -LiteralPath $old -Force |
        Where-Object { -not (Test-Path -LiteralPath (Join-Path $dir $_.Name)) } |
        ForEach-Object { Move-Item -LiteralPath $_.FullName -Destination $dir }
      Remove-Item -Recurse -Force -LiteralPath $old
    } catch { Write-Host "note: a part of the version before is still in $old" }
  }

  # The verified release in $dest; or, in words, why there is none to use.
  function Get-Release($arch, $dest) {
    $asset = "regent-windows-$arch.zip"
    $url = "https://github.com/$repo/releases/latest/download/$asset"
    $tmp = Join-Path $env:TEMP "regent-install.zip"
    Write-Host "-> downloading $asset from $repo (latest release, about 100 MB)..."
    try {
      try { Get-File $url $tmp }
      catch {
        if ($_.Exception.Response -and [int]$_.Exception.Response.StatusCode -eq 404) { return "There is no Regent release for windows-$arch." }
        throw "the download didn't work: $($_.Exception.Message) Try again later. Nothing was changed."
      }
      try { Invoke-WebRequest -Uri "$url.sha256" -OutFile "$tmp.sha256" -UseBasicParsing }
      catch {
        # v0.1.1 is older than the checksum files, so its own is written down here.
        if ($repo -ne "Regent33/Regent" -or $arch -ne "x86_64") { return "No checksum is published for $asset - refusing the unverified archive." }
        Write-Host "using the pinned v0.1.1 checksum for $asset"
        "4EC1ECB32239E8B8C47FDF07844125317DF49AF6FD7C0B2A6758E94BBA76B859" | Set-Content -LiteralPath "$tmp.sha256" -Encoding ascii
      }
      $expected = ((Get-Content -LiteralPath "$tmp.sha256" -Raw) -split '\s+' | Where-Object { $_ })[0]
      $actual = (Get-FileHash -LiteralPath $tmp -Algorithm SHA256).Hash
      if ($expected -notmatch '^[0-9a-fA-F]{64}$' -or $actual -ne $expected) { return "The checksum of $asset is wrong - refusing the archive." }
      Write-Host "verified $asset (sha256)"
      Expand-Zip $tmp $dest
    } finally { Remove-Item -LiteralPath $tmp, "$tmp.sha256" -Force -ErrorAction SilentlyContinue }
  }

  # Regent's newest source, built here. Only after a yes: it takes long.
  function Build-Regent($why, $dest) {
    Write-Host $why
    Write-Host "Regent can be built here from his newest source code instead. That takes 20 minutes or more, and git, Rust and Bun."
    if ($env:REGENT_FROM_SOURCE -ne "1") {
      if (-not (Test-Person)) { throw "there is no terminal to ask on, so nothing was built. Set REGENT_FROM_SOURCE=1 to build without asking." }
      if ((Read-Host "Build it? [y/N]") -notmatch '^\s*y(es)?\s*$') { throw "nothing was built." }
    }
    foreach ($t in @(@('git', 'https://git-scm.com'), @('cargo', 'https://rustup.rs'), @('bun', 'https://bun.sh'))) {
      if (-not (Get-Command $t[0] -ErrorAction SilentlyContinue)) { throw "building needs $($t[0]): $($t[1])" }
    }
    function Assert-Built($what) { if ($LASTEXITCODE -ne 0) { throw "$what did not build." } }
    $src = if ($env:REGENT_SRC_DIR) { $env:REGENT_SRC_DIR } else { Join-Path $homeDir "src" }
    if (Test-Path (Join-Path $src ".git")) { git -C $src pull --ff-only } else { git clone --depth 1 "https://github.com/$repo" $src }
    Push-Location $src
    try {
      cargo build --release --locked -p regent-deacon -p regent-gateway
      Assert-Built "the engine"
      Push-Location (Join-Path $src "src\regent-cli")
      try { bun install --frozen-lockfile; bun run compile } finally { Pop-Location }
      Assert-Built "the terminal program"
      foreach ($file in "target\release\regent-deacon.exe", "target\release\regent-gateway.exe", "src\regent-cli\dist\regent-cli.exe") {
        Copy-Item (Join-Path $src $file) $dest -Force
      }
      # Without a voice server everything but the microphone works, so that one
      # may fail. It needs its libraries beside it: without them it can't start.
      cargo build --release --locked -p regent-voice-server
      if ($LASTEXITCODE -eq 0) {
        foreach ($file in "regent-voice-server.exe", "sherpa-onnx-c-api.dll", "onnxruntime.dll", "onnxruntime_providers_shared.dll") {
          $built = Join-Path $src "target\release\$file"
          if (Test-Path $built) { Copy-Item $built $dest -Force }
        }
      } else {
        Write-Host "note: regent-voice-server did not build. Everything else is installed; the microphone and Butler Mode need it."
      }
    } finally { Pop-Location }
  }

  # Optional ffmpeg for the camera: version/hash pinned; failure is non-fatal.
  function Install-Ffmpeg {
    $FFMPEG_VERSION = "8.1.2"
    $FFMPEG_SHA256 = "DB580001CAA24AC104C8CB856CD113A87B0A443F7BDF47D8C12B1D740584A2EC"
    $target = Join-Path $binDir "ffmpeg.exe"
    if ($env:REGENT_NO_FFMPEG -or (Test-Path -LiteralPath $target) -or (Get-Command ffmpeg -ErrorAction SilentlyContinue)) { return }
    $tmp = Join-Path $env:TEMP "regent-ffmpeg.zip"
    try {
      Write-Host "-> fetching ffmpeg $FFMPEG_VERSION for camera capture (optional, 105 MB)..."
      Get-File "https://www.gyan.dev/ffmpeg/builds/packages/ffmpeg-$FFMPEG_VERSION-essentials_build.zip" $tmp
      if ((Get-FileHash -LiteralPath $tmp -Algorithm SHA256).Hash -ne $FFMPEG_SHA256) {
        Write-Host "   (ffmpeg checksum mismatch - skipping; camera will prompt to install it later)"
        return
      }
      Add-Type -AssemblyName System.IO.Compression.FileSystem
      $zip = [System.IO.Compression.ZipFile]::OpenRead($tmp)
      try {
        # Of everything in there only ffmpeg.exe is needed.
        $entry = $zip.Entries | Where-Object { $_.Name -eq "ffmpeg.exe" } | Select-Object -First 1
        if ($entry) {
          [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target, $true)
          Write-Host "   camera ready (ffmpeg -> $target)"
        }
      } finally { $zip.Dispose() }
    } catch { Write-Host "   (couldn't fetch ffmpeg; camera will prompt to install it when first used)" }
    finally { Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue }
  }

  # Preserve raw %VAR% entries and the existing REG_SZ/REG_EXPAND_SZ type when
  # prepending $dir; the Environment APIs would expand and downgrade the value.
  function Add-UserPath($dir) {
    $key = Get-Item 'HKCU:\Environment'
    $raw = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $kind = try { $key.GetValueKind('Path') } catch { 'ExpandString' }
    if (($raw -split ';' | Where-Object { $_ }) -contains $dir) { return $false }
    Set-ItemProperty 'HKCU:\Environment' -Name Path -Value $(if ($raw) { "$dir;$raw" } else { $dir }) -Type $kind
    # A raw registry write tells nobody, and Explorer then keeps handing new
    # shells its cached copy until the next sign-out: say it ourselves.
    if (-not ('Regent.Env' -as [type])) {
      Add-Type -Namespace Regent -Name Env -MemberDefinition '[DllImport("user32.dll", SetLastError=true, CharSet=CharSet.Auto)] public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);'
    }
    $out = [UIntPtr]::Zero
    # HWND_BROADCAST, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG, 5 s: no hung window stops us.
    [void][Regent.Env]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$out)
    return $true
  }

  Assert-NotRunning $binDir
  $fresh = "$binDir.new-$PID"
  # A folder that is new or empty is his alone: uninstalling may take it whole.
  if ($homeDir -ne (Join-Path $env:USERPROFILE ".regent") -and -not (Get-ChildItem -LiteralPath $homeDir -Force -ErrorAction SilentlyContinue)) {
    New-Item -ItemType Directory -Force $homeDir | Out-Null
    Set-Content -LiteralPath (Join-Path $homeDir ".regent-home") -Value "Regent's own folder. Removing Regent with --purge deletes it." -Encoding ascii
  }
  New-Item -ItemType Directory -Force $fresh | Out-Null
  try {
    if ($env:REGENT_LOCAL_ARCHIVE -and (Test-Path -LiteralPath $env:REGENT_LOCAL_ARCHIVE)) {
      Write-Host "-> installing from local archive (offline): $env:REGENT_LOCAL_ARCHIVE"
      Expand-Zip $env:REGENT_LOCAL_ARCHIVE $fresh
    } else {
      $arch = if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq "Arm64") { "aarch64" } else { "x86_64" }
      $why = Get-Release $arch $fresh
      if ($why) { Build-Regent $why $fresh }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $fresh "regent-cli.exe"))) { throw "that archive holds no Regent. Nothing was changed." }
    # The CLI finds the engine beside itself. %~dp0 is the folder the shim is in:
    # a written-out path breaks for a user name with letters outside ASCII.
    "@echo off`r`n`"%~dp0regent-cli.exe`" %*" | Set-Content -LiteralPath (Join-Path $fresh "regent.cmd") -Encoding ascii
    Assert-NotRunning $binDir -End
    Switch-Folder $fresh $binDir
  } finally { Remove-Item -Recurse -Force -LiteralPath $fresh -ErrorAction SilentlyContinue }
  Install-Ffmpeg
  # REGENT_NO_PATH lets the GUI installer honour an unticked "add to PATH".
  if (-not $env:REGENT_NO_PATH -and (Add-UserPath $binDir)) {
    Write-Host "added $binDir to your user PATH (open a new terminal to pick it up)"
  }
  Write-Host "installed to $binDir"
  Write-Host "If setup does not open here, run 'regent' to start it."
  Write-Host "Each provider keeps its own key: add or change them in Settings -> API keys, or with 'regent keys'."
  if (Test-Person) {
    Write-Host "`n-> starting first-time setup..."
    & (Join-Path $binDir "regent-cli.exe") setup
  }
}

try { Install-Regent }
catch {
  Write-Host "`nRegent was not installed: $($_.Exception.Message)"
  if ($PSCommandPath) { throw }  # run as a file, it has to end with an error code
}
