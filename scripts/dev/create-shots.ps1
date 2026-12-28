# Screenshots of the Create page for design review, from the dev-only
# `/dev/create` fixture route (real components, made-up data). Starts the
# Desktop Vite dev server, captures every state x theme x window size (plus the
# Export and History popovers open, and at 1440 the size menu, a Custom size
# and a focus ring) with headless Edge, then stops the server.
#
#   powershell -File scripts/dev/create-shots.ps1 -Out C:\path\to\shots [-Only motion,start]
param(
  [Parameter(Mandatory = $true)][string]$Out,
  [string[]]$Only = @(),
  # Not 3000: that is the Tauri dev server's port, and it may be in use.
  [int]$Port = 3100
)
$ErrorActionPreference = 'Stop'
# `-File` hands "a,b" over as one string.
$Only = @($Only | ForEach-Object { $_ -split ',' } | Where-Object { $_ })
$desktop = (Resolve-Path (Join-Path $PSScriptRoot '..\..\src\regent-app\Desktop')).Path
$edge = @("${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe", "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe") |
  Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $edge) { throw 'Microsoft Edge was not found.' }
New-Item -ItemType Directory -Force $Out | Out-Null
$origin = "http://127.0.0.1:$Port"
function Test-Up { try { Invoke-WebRequest "$origin/" -UseBasicParsing -TimeoutSec 2 | Out-Null; $true } catch { $false } }

# A dev server already on the port is used as it is and left running. A new one
# ignores src-tauri: a cargo build there locks files and crashes Vite's watcher.
$server = $null
if (-not (Test-Up)) {
  $serve = "import { createServer } from 'vite'; const s = await createServer({ server: { host: '127.0.0.1', port: $Port, strictPort: true, watch: { ignored: ['**/src-tauri/**', '**/out/**'] } } }); await s.listen();"
  $server = Start-Process -FilePath 'node' -ArgumentList '--input-type=module', '-e', "`"$serve`"" -WorkingDirectory $desktop -PassThru -WindowStyle Hidden
  $deadline = (Get-Date).AddSeconds(60)
  while (-not (Test-Up)) {
    if ((Get-Date) -gt $deadline) { throw "The dev server did not answer on port $Port." }
    Start-Sleep -Milliseconds 500
  }
}

# --no-sandbox: on this Windows build Edge's sandboxed renderer crashes on every
# page, and --screenshot then waits forever. The page is our own dev fixture.
function Save-Shot([string]$name, [string]$query, [int]$w, [int]$h) {
  $file = Join-Path $Out "$name.png"
  $argv = @('--headless=new', '--no-sandbox', '--disable-gpu', '--hide-scrollbars', '--no-first-run',
    "--user-data-dir=$(Join-Path $Out '.edge-profile')", '--virtual-time-budget=8000',
    "--window-size=$w,$h", "--screenshot=$file", "$origin/dev/create?$query&still")
  $p = Start-Process -FilePath $edge -ArgumentList $argv -PassThru -WindowStyle Hidden
  if (-not $p.WaitForExit(60000)) { & taskkill /PID $p.Id /T /F | Out-Null; Write-Warning "timed out: $name"; return }
  Write-Output $file
}

try {
  # The first load compiles every module: warm it so no shot catches a blank page.
  Save-Shot '_warm' 'state=motion' 800 600 | Out-Null
  Remove-Item (Join-Path $Out '_warm.png') -ErrorAction SilentlyContinue
  foreach ($size in @(@(1440, 900), @(1180, 760))) {
    foreach ($theme in @('light', 'dark')) {
      $tag = "$theme-$($size[0])x$($size[1])"
      $shots = @{}
      foreach ($st in 'start', 'old', 'making', 'motion', 'mockup', 'loading') { $shots["$st-$tag"] = "state=$st&theme=$theme" }
      foreach ($open in 'export', 'history') { $shots["motion-$open-$tag"] = "state=motion&theme=$theme&open=$open" }
      if ($size[0] -eq 1440) {
        # The size menu open, a Custom size, and (dark) a keyboard focus ring on the transport.
        $shots["motion-size-$tag"] = "state=motion&theme=$theme&open=size"
        $shots["motion-custom-$tag"] = "state=motion&theme=$theme&open=size&pick=Custom"
        if ($theme -eq 'dark') { $shots["motion-focus-$tag"] = "state=motion&theme=$theme&focus=Play" }
      }
      foreach ($name in $shots.Keys | Sort-Object) {
        if ($Only.Count -gt 0 -and -not ($Only | Where-Object { $name.StartsWith($_) })) { continue }
        Save-Shot $name $shots[$name] $size[0] $size[1]
      }
    }
  }
} finally {
  # node starts no children here, but stop the tree to be sure.
  if ($server) { & taskkill /PID $server.Id /T /F 2>$null | Out-Null }
}
