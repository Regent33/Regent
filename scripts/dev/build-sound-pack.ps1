# Builds the Regent CC0 sound pack (regent-sounds-v1.zip) from Kenney.nl
# audio packs that a person downloaded and unzipped by hand. It fetches
# nothing. Every Kenney pack is CC0 1.0 (https://kenney.nl/support), so
# rehosting is allowed; the pack still credits Kenney in CREDITS.txt.
#
#   pwsh scripts/dev/build-sound-pack.ps1 -Source D:\kenney -Out D:\out
#
# -Source holds one folder per Kenney pack (e.g. "Interface Sounds",
# "Impact Sounds", "Music Jingles", "Digital Audio", "Sci-Fi Sounds").
# Each rule below picks files from the packs whose folder name matches, into
# one category, up to a count. Ids are `<category>/<name>` in a-z, 0-9, - and
# _ (what setup_sounds accepts). Durations come from ffprobe.
# The release steps (upload, pin) are in
# docs/superpowers/plans/2026-11-22-d2-sound-pack-release.md.
param(
    [Parameter(Mandatory)] [string] $Source,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Ffprobe = "ffprobe"
)
$ErrorActionPreference = 'Stop'

# Pack folder (wildcard), file filter, category, tags added to every file, how many.
$rules = @(
    @{ Pack = '*Interface*'; Filter = 'click*';    Category = 'ui';      Tags = 'click button ui';         Max = 20 },
    @{ Pack = '*Interface*'; Filter = 'confirm*';  Category = 'ui';      Tags = 'confirm success ui';      Max = 10 },
    @{ Pack = '*Interface*'; Filter = 'error*';    Category = 'ui';      Tags = 'error fail ui';           Max = 8 },
    @{ Pack = '*Interface*'; Filter = 'switch*';   Category = 'ui';      Tags = 'switch toggle ui';        Max = 8 },
    @{ Pack = '*Interface*'; Filter = 'select*';   Category = 'ui';      Tags = 'select pick ui';          Max = 8 },
    @{ Pack = '*Interface*'; Filter = 'toggle*';   Category = 'ui';      Tags = 'toggle switch ui';        Max = 4 },
    @{ Pack = '*Interface*'; Filter = 'open*';     Category = 'ui';      Tags = 'open appear ui';          Max = 4 },
    @{ Pack = '*Interface*'; Filter = 'close*';    Category = 'ui';      Tags = 'close dismiss ui';        Max = 4 },
    @{ Pack = '*Interface*'; Filter = 'drop*';     Category = 'ui';      Tags = 'drop place ui';           Max = 4 },
    @{ Pack = '*Interface*'; Filter = 'glass*';    Category = 'ui';      Tags = 'glass chime ui';          Max = 6 },
    @{ Pack = '*Interface*'; Filter = 'tick*';     Category = 'ui';      Tags = 'tick tock ui';            Max = 3 },
    # Kenney's packs have no file named "whoosh" or "swipe"; their maximize,
    # minimize and scroll sounds are the short swishes a transition needs.
    @{ Pack = '*Interface*'; Filter = 'maximize*'; Category = 'whoosh';  Tags = 'whoosh swish transition in';  Max = 9 },
    @{ Pack = '*Interface*'; Filter = 'minimize*'; Category = 'whoosh';  Tags = 'whoosh swish transition out'; Max = 9 },
    @{ Pack = '*Interface*'; Filter = 'scroll*';   Category = 'whoosh';  Tags = 'whoosh swish scroll';         Max = 5 },
    @{ Pack = '*Impact*';    Filter = '*';         Category = 'impact';  Tags = 'impact hit thud';         Max = 25 },
    @{ Pack = '*Jingle*';    Filter = '*';         Category = 'jingle';  Tags = 'jingle music sting';      Max = 30 },
    @{ Pack = '*Digital*';   Filter = '*';         Category = 'digital'; Tags = 'digital beep tech';       Max = 20 },
    @{ Pack = '*Sci*';       Filter = '*';         Category = 'scifi';   Tags = 'scifi laser space';       Max = 20 }
)

$root = Join-Path $Out 'regent-sounds-v1'
if (Test-Path $root) { throw "$root already exists; choose an empty -Out" }
New-Item -ItemType Directory -Force $root | Out-Null

function Get-Id([string] $name) {
    ($name.ToLowerInvariant() -replace '[^a-z0-9_-]+', '-').Trim('-')
}

$sounds = New-Object System.Collections.Generic.List[object]
$taken = @{}
foreach ($rule in $rules) {
    $packs = Get-ChildItem -Directory $Source | Where-Object Name -like $rule.Pack
    $files = $packs | ForEach-Object {
        Get-ChildItem -Recurse -File -Path $_.FullName -Filter "$($rule.Filter).ogg"
    } | Sort-Object Name | Select-Object -First $rule.Max
    foreach ($f in $files) {
        $name = Get-Id $f.BaseName
        $id = "$($rule.Category)/$name"
        if ($name -eq '' -or $taken.ContainsKey($id)) { continue }
        $taken[$id] = $true
        $dir = Join-Path $root $rule.Category
        New-Item -ItemType Directory -Force $dir | Out-Null
        Copy-Item $f.FullName (Join-Path $dir "$name.ogg")
        $secs = [double](& $Ffprobe -v error -show_entries format=duration -of csv=p=0 $f.FullName)
        $words = ($name -split '[-_]' | Where-Object { $_ -match '^[a-z]{3,}$' })
        $tags = @(($rule.Tags -split ' ') + $words | Select-Object -Unique)
        $sounds.Add([ordered]@{ id = $id; file = "$id.ogg"; tags = $tags; seconds = [math]::Round($secs, 2) })
    }
}
if ($sounds.Count -eq 0) { throw "no sounds matched under $Source" }

$index = [ordered]@{ version = 1; source = 'Kenney.nl (CC0 1.0)'; sounds = $sounds }
$utf8 = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText((Join-Path $root 'index.json'), ($index | ConvertTo-Json -Depth 5), $utf8)
[IO.File]::WriteAllText((Join-Path $root 'LICENSE.txt'), @"
CC0 1.0 Universal (public domain dedication)

The sounds in this pack were made by Kenney (www.kenney.nl) and released
under CC0 1.0: you may copy, change, share and use them, also commercially,
without asking and without credit. Full text:
https://creativecommons.org/publicdomain/zero/1.0/legalcode
"@, $utf8)
$packsUsed = (Get-ChildItem -Directory $Source | ForEach-Object Name) -join ', '
[IO.File]::WriteAllText((Join-Path $root 'CREDITS.txt'), @"
Regent CC0 sound pack v1: $($sounds.Count) sounds curated from Kenney.nl
audio packs ($packsUsed). Thank you, Kenney: https://kenney.nl
"@, $utf8)

$zip = Join-Path $Out 'regent-sounds-v1.zip'
# Entry names must use "/" (the zip format's separator). Windows PowerShell
# 5.1's Compress-Archive writes "\", which other unzippers keep as part of the
# name, so the zip is written entry by entry instead.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
try {
    # Long-form paths on both sides (an 8.3 -Out would shift the cut).
    $base = (Get-Item $root).Parent.FullName.TrimEnd('\') + '\'
    Get-ChildItem -Recurse -File (Get-Item $root).FullName | Sort-Object FullName | ForEach-Object {
        $entry = $_.FullName.Substring($base.Length).Replace('\', '/')
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $archive, $_.FullName, $entry, [IO.Compression.CompressionLevel]::Optimal)
    }
} finally { $archive.Dispose() }
$item = Get-Item $zip
$hash = (Get-FileHash -Algorithm SHA256 $zip).Hash
"sounds: $($sounds.Count)"
"zip:    $zip"
"bytes:  $($item.Length)"
"sha256: $hash"
