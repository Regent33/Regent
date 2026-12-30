# Which source does install-desktop.ps1 build? Only one it was told to use. It
# used to take any folder above the current one with the right file name in it, so
# the one-liner ran a stranger's scripts\install.ps1 (blind audit 2026-12-28).
# git, cargo and bun are stand-ins. Every case ends before the script would touch
# the registry: the engine it looks for then is never there.
$ErrorActionPreference = 'Stop'
$script = (Resolve-Path (Join-Path $PSScriptRoot '..\install-desktop.ps1')).Path
$script:fail = 0
function Ok($cond, $msg, $detail) {
  if ($cond) { Write-Host "  PASS $msg"; return }
  $script:fail++
  Write-Host "  FAIL $msg"
  $detail | ForEach-Object { Write-Host "       | $_" }
  if ($env:GITHUB_ACTIONS) { Write-Host "::error title=verify-install-desktop::$msg" }
}

$work = Join-Path ([IO.Path]::GetTempPath()) ('regent-desktop-' + [guid]::NewGuid().ToString('N'))
$stubs = Join-Path $work 'stubs'
$empty = Join-Path $work 'empty'
$person = Join-Path $work 'person'
New-Item -ItemType Directory -Force $stubs, $empty, $person | Out-Null
try {
  foreach ($name in 'git', 'cargo', 'bun') {
    Set-Content -LiteralPath (Join-Path $stubs "$name.cmd") -Value "@echo $name %*`r`n@exit /b 0" -Encoding ascii
  }
  # Something that looks like Regent's source, and says when it is used.
  function New-Checkout($name) {
    $root = Join-Path $work $name
    $app = Join-Path $root 'src\regent-app\Desktop\src-tauri'
    New-Item -ItemType Directory -Force $app, (Join-Path $root 'scripts'), (Join-Path $root 'docs\deep') | Out-Null
    Set-Content -LiteralPath (Join-Path $app 'tauri.conf.json') -Value '{}' -Encoding ascii
    Set-Content -LiteralPath (Join-Path $root 'scripts\install.ps1') -Value "Write-Host 'RAN $name'" -Encoding ascii
    Copy-Item -LiteralPath $script -Destination (Join-Path $root 'scripts\install-desktop.ps1')
    $root
  }
  $stranger = New-Checkout 'stranger'
  $mine = New-Checkout 'mine'

  function Invoke-Script($cwd, $command) {
    $begin = "`$env:PATH='$stubs;' + `$env:PATH; `$env:USERPROFILE='$person'; " +
      "`$env:REGENT_BIN_DIR='$person\bin'; `$env:REGENT_SRC_DIR='$person\src'; Set-Location '$cwd'; "
    $before = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { (& powershell -NoProfile -ExecutionPolicy Bypass -Command ($begin + $command) 2>&1) -join "`n" }
    finally { $ErrorActionPreference = $before }
  }
  $oneLiner = "Get-Content -Raw -Encoding UTF8 -LiteralPath '$script' | Invoke-Expression"

  Write-Host 'install-desktop.ps1 - whose source it builds'
  foreach ($cwd in $stranger, (Join-Path $stranger 'docs\deep'), $empty) {
    $out = Invoke-Script $cwd $oneLiner
    Ok ($out -notmatch 'RAN') "the one-liner runs nothing from where you stand: $(Split-Path $cwd -Leaf)" $out
    Ok ($out -match 'git\s+clone') 'and downloads the source' $out
  }
  $file = "& '$mine\scripts\install-desktop.ps1'"
  $out = Invoke-Script $mine $file
  Ok ($out -match 'RAN mine') 'started as a file it builds its own checkout' $out
  $out = Invoke-Script $stranger $file
  Ok ($out -match 'RAN mine') 'its own also when you stand in another one' $out
  $out = Invoke-Script $empty "& '$script' -Source '$mine'"
  Ok ($out -match 'RAN mine') 'a folder that you name is used' $out
  foreach ($wrong in "-Source '$empty'", '-Source') {
    $out = Invoke-Script $stranger "$file $wrong"
    Ok ($out -match 'needs a folder' -and $out -notmatch 'RAN|clone') "it stops at a wrong or missing folder: $($wrong.Replace($work, ''))" $out
  }
} finally {
  Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
Write-Host "verify-install-desktop.ps1: $script:fail failed"
if ($script:fail -gt 0) { exit 1 }
