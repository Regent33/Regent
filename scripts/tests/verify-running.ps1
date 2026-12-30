# What install.ps1 does when Regent runs: it leaves what a person has open, and
# ends what has no window. With made-up programs in a folder of their own.
$ErrorActionPreference = 'Stop'
$installer = (Resolve-Path (Join-Path $PSScriptRoot '..\install.ps1')).Path
$tree = [Management.Automation.Language.Parser]::ParseFile($installer, [ref]$null, [ref]$null)
$rule = $tree.Find({ param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Assert-NotRunning' }, $true)
. ([scriptblock]::Create($rule.Extent.Text))

$bin = Join-Path ([IO.Path]::GetTempPath()) ('regent-running-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $bin | Out-Null
$failed = 0
function Ok($right, $what) { if ($right) { "  PASS $what" } else { $script:failed++; "  FAIL $what" } }
function Refused([switch]$End) { try { Assert-NotRunning $bin -End:$End; '' } catch { "$_" } }
function Alive { @(Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($bin) }).Count }
try {
  # Starts the program it is given, if any, and then waits. With `leave` it ends
  # half a second after the one that started it.
  $code = 'using System; using System.Diagnostics; using System.Threading; class P { static void Main(string[] a) { if (a.Length > 0 && a[0] == "leave") { var by = Process.GetProcessById(int.Parse(a[1])); by.WaitForExit(); Thread.Sleep(500); return; } if (a.Length > 0) { var s = new ProcessStartInfo(a[0], "leave " + Process.GetCurrentProcess().Id); s.UseShellExecute = false; Process.Start(s); } Thread.Sleep(90000); } }'
  Add-Type -TypeDefinition $code -OutputAssembly "$bin\regent-voice-server.exe" -OutputType ConsoleApplication
  foreach ($n in 'regent-deacon', 'regent-gateway', 'regent-cli', 'Regent') { Copy-Item "$bin\regent-voice-server.exe" "$bin\$n.exe" }
  $engine = "`"$bin\regent-deacon.exe`""  # a user name can have a space

  Ok ((Refused -End) -eq '') 'nothing runs: it goes on'

  foreach ($open in 'regent-cli', 'Regent') {
    $p = Start-Process "$bin\$open.exe" $engine -PassThru -WindowStyle Hidden; Start-Sleep 1
    Ok ((Refused -End) -like 'Regent is open*') "$open is open: it asks the person to close it"
    Ok ((Alive) -eq 2) "$open and its engine go on running"
    Stop-Process $p; Start-Sleep 1
  }

  foreach ($n in 'regent-voice-server', 'regent-gateway') { Start-Process "$bin\$n.exe" $engine -WindowStyle Hidden }
  Start-Sleep 1
  Ok ((Refused) -eq '' -and (Alive) -eq 4) 'before the download the background goes on'
  $clock = [Diagnostics.Stopwatch]::StartNew()
  Ok ((Refused -End) -eq '' -and (Alive) -eq 0) 'then the voice, messaging and their engines end'
  Ok ($clock.Elapsed.TotalSeconds -gt 0.5 -and $clock.Elapsed.TotalSeconds -lt 10) 'an engine may finish by itself'
} finally {
  Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($bin) } | Stop-Process -Force
  Start-Sleep 1; Remove-Item -Recurse -Force $bin
}
if ($failed) { "$failed failed"; exit 1 }
