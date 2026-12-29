# Makes the key that signs Regent's releases. The owner runs it once, and again
# only to replace a key. Afterwards:
#   - the private half is in GitHub's `release` environment, where only the
#     signing step of a release can use it, and in one backup file of yours;
#   - the public half is in src/shared/contracts/releaseSigners.json, which is
#     built into Regent. Commit that file before the next release.
# The private half is never shown.
#   powershell -ExecutionPolicy Bypass -File scripts\release\new-signing-key.ps1
[CmdletBinding()]
param(
    [string]$Repo = 'Regent33/Regent',
    [string]$Backup = (Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Regent signing key')
)
$ErrorActionPreference = 'Stop'
$OutputEncoding = [Text.Encoding]::ASCII # what gh reads must not begin with a mark
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$signers = Join-Path $root 'src\shared\contracts\releaseSigners.json'

function Find-Program([string]$name, [string[]]$places) {
    $found = Get-Command $name -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { return $found.Source }
    foreach ($place in $places) { if (Test-Path -LiteralPath $place) { return $place } }
    throw "$name isn't installed"
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { throw "$what failed" } }

$gh = Find-Program 'gh' @("$env:LOCALAPPDATA\Microsoft\WinGet\Links\gh.exe", "$env:ProgramFiles\GitHub CLI\gh.exe")
$openssl = Find-Program 'openssl' @("$env:ProgramFiles\Git\usr\bin\openssl.exe", "$env:ProgramFiles\Git\mingw64\bin\openssl.exe")
& $gh auth status | Out-Null; Assert-Ok 'Signing in to GitHub (run: gh auth login)'

# regent-2026a, then b, c...
$known = @(Get-Content -LiteralPath $signers -Raw | ConvertFrom-Json | ForEach-Object { $_ })
$year = (Get-Date).Year
$letter = [char]([int][char]'a' + @($known | Where-Object { $_.id -like "regent-$year*" }).Count)
$id = "regent-$year$letter"
$file = Join-Path $Backup "$id.txt"
if (Test-Path -LiteralPath $file) { throw "$file exists already" }

Write-Host "This makes the signing key $id for $Repo."
Write-Host "Your backup will be: $file"
if ((Read-Host 'Go on? (y/n)') -notmatch '^y') { Write-Host 'Nothing was done.'; exit 0 }

New-Item -ItemType Directory -Force -Path $Backup | Out-Null
& $openssl genpkey -algorithm ed25519 -out $file; Assert-Ok 'Making the key'
# Only this account can open the backup.
& icacls $file /inheritance:r /grant:r "$([Security.Principal.WindowsIdentity]::GetCurrent().Name):F" | Out-Null
Assert-Ok 'Closing the backup to others'

# The last 32 bytes of the DER form are the public key itself.
$der = Join-Path $Backup "$id.public"
& $openssl pkey -in $file -pubout -outform DER -out $der; Assert-Ok 'Reading the public half'
$bytes = [IO.File]::ReadAllBytes($der); Remove-Item -LiteralPath $der
$public = -join ($bytes[($bytes.Length - 32)..($bytes.Length - 1)] | ForEach-Object { $_.ToString('x2') })

# Only a release from `main` or a version tag may use the environment.
$rules = '{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}'
$rules | & $gh api --method PUT "repos/$Repo/environments/release" --input - | Out-Null; Assert-Ok 'Making the environment'
foreach ($rule in '{"name":"main","type":"branch"}', '{"name":"v*","type":"tag"}') {
    # Fails when it is there already, which is fine.
    $rule | & $gh api --method POST "repos/$Repo/environments/release/deployment-branch-policies" --input - 2>$null | Out-Null
}
Get-Content -LiteralPath $file -Raw | & $gh secret set REGENT_SIGNING_KEY --env release --repo $Repo; Assert-Ok 'Saving the key on GitHub'

$lines = @($known) + [pscustomobject]@{ id = $id; public = $public } | ForEach-Object { "  { ""id"": ""$($_.id)"", ""public"": ""$($_.public)"" }" }
[IO.File]::WriteAllText($signers, "[`n" + ($lines -join ",`n") + "`n]`n")

Write-Host ''
Write-Host "Done. GitHub signs with $id from the next release on."
Write-Host "1. Copy $file to a USB stick or a password manager. Without it a lost key means new installs."
Write-Host '2. Never send it to anybody, and never put it into the project folder.'
Write-Host "3. Commit $signers."
