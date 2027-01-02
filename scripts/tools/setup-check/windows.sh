#!/bin/bash
# Regent Setup on a new Windows, clicked through as a person would.
#   windows.sh <Regent Setup_…-setup.exe> <folder for the pictures>
set -u
setup=$1 out=$2 exe=.exe
. "$(dirname "$0")/common.sh"
ps() { timeout 180 powershell -NoProfile -Command "$@" </dev/null; }
local_app=$(cygpath -u "$LOCALAPPDATA") dir="$(cygpath -u "$LOCALAPPDATA")/Programs/Regent"
screens() { bun "$here/screens.ts" 9222 "$@"; }
pic() { cygpath -m "$out/$1.png"; }

# GitHub's computers carry Microsoft's C++ libraries, a new Windows doesn't.
# Those named _clr0400 are Windows' own: without them no PowerShell starts.
ps 'Get-ChildItem C:\Windows\System32 -Include msvcp140*.dll,vcruntime140*.dll -Exclude *_clr0400* -Recurse -Depth 0 | % { takeown /f $_.FullName | Out-Null; icacls $_.FullName /grant "*S-1-5-32-544:F" | Out-Null; Rename-Item $_.FullName ($_.Name + ".away") }; (Get-ChildItem C:\Windows\System32\*.dll.away).Count' | sed 's/^/C++ libraries put away: /'
says "this computer still works without them" "^5" ps '$PSVersionTable.PSVersion.Major'
# Setup and the App let themselves be looked into. Not with the variable
# WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: a program with administrator rights
# ignores it since WebView2 150 (MicrosoftEdge/WebView2Feedback#5640).
ps '[Microsoft.Win32.Registry]::SetValue("HKEY_LOCAL_MACHINE\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments","*","--remote-debugging-port=9222")'
# What a person would see.
screen() { # name of the picture
  PICTURE="$(pic "$1")" ps 'Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $b=[Windows.Forms.SystemInformation]::VirtualScreen; $i=New-Object Drawing.Bitmap $b.Width,$b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location,[Drawing.Point]::Empty,$b.Size); $i.Save($env:PICTURE)'
}
# The same, and what runs, when a window can't be looked into.
stuck() { # name
  screen "$1-stuck"; ps 'Get-CimInstance Win32_Process | ? { $_.Name -match "regent|webview2|uninstall" } | % { "$($_.ProcessId) $($_.Name) $($_.CommandLine)" } | % { $_.Substring(0,[Math]::Min(300,$_.Length)) }; "still there:"; (Get-ChildItem "$env:LOCALAPPDATA\Programs\Regent" -Recurse -File).FullName; "running from there:"; Get-Process | ? { $_.Path -like "*Programs\Regent*" -or $_.Modules.FileName -like "*Programs\Regent*" } | % { "$($_.Id) $($_.Name)" }' > "$out/$1-stuck.txt" 2>&1
}

install() { # name for the pictures, what the first button says, a folder of his own
  "$setup" & sleep 3  # the file as people get it: one double-click, and the window is there
  screens wait "Built to serve" 120 shot "$(pic "$1-1-welcome")" click "$2" wait "Free and open source" shot "$(pic "$1-2-license")" \
    click Continue wait "Where should Regent go" ${3:+click Folder replace "$3"} shot "$(pic "$1-3-folder")" click Install \
    wait "is ready" 240 shot "$(pic "$1-4-ready")" && ok "$1: Setup goes through" || { no "$1: Setup stopped on the way"; stuck "$1-setup"; }
}
# A program of somebody else's that is called like one of Regent's (Windows' own
# ping, which runs for a while): whatever Setup does, it goes on.
theirs="$(cygpath -u "$TEMP")/theirs"; mkdir -p "$theirs"
named() { cp /c/Windows/System32/PING.EXE "$1"; "$1" -n 3000 127.0.0.1 > /dev/null 2>&1 & }
close_setup() { ps 'Stop-Process -Name regent-installer -Force -EA 0'; sleep 5; }
remove() { # name
  "$dir/uninstall.exe" & sleep 3
  screens wait "Remove Regent?" 60 shot "$(pic "$1-1-confirm")" click "Remove Regent" wait "is removed" 120 shot "$(pic "$1-2-removed")" click Close \
    && ok "$1: removing goes through" || { no "$1: removing stopped on the way"; stuck "$1-removing"; }
  sleep 8; gone "$1: the program folder" "$dir"
  says "$1: no Regent runs any more" "^0" ps '@(Get-Process regent*,Regent -EA 0 | ? { $_.Path -notlike "*\theirs\*" }).Count'
  says "$1: somebody else's program goes on" "^1" ps '@(Get-Process regent-voice-server -EA 0 | ? { $_.Path -like "*\theirs\*" }).Count'
  says "$1: PATH doesn't name it" "^False" ps '[string]([Environment]::GetEnvironmentVariable("Path","User") -like "*\Regent\bin*")'
  says "$1: not under Installed apps" "^False" ps 'Test-Path HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Regent'
}

named "$theirs/regent-voice-server.exe"

# 1. A computer that never had Regent.
install new "Set up Regent"
screens click "Open Regent"; sleep 12
says "new: the App opens, and his window answers" "^True" ps '$a=@(Get-Process Regent -EA 0 | ? { $_.MainWindowHandle -ne 0 }); [string]($a.Count -eq 1 -and $a[0].Responding)'
screen new-5-app
ps 'Stop-Process -Name Regent,regent-desktop -Force -EA 0'; sleep 3
pretend; works "$dir/bin" new
says "new: a new terminal knows regent" "$version" ps '$env:Path=[Environment]::GetEnvironmentVariable("Path","Machine")+";"+[Environment]::GetEnvironmentVariable("Path","User"); regent --version'
says "new: Regent is in the Start menu" "^True" ps 'Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Regent.lnk"'
remove new; [ -s "$HOME/.regent/config.yaml" ] && ok "new: what he knows stays" || no "new: ~/.regent is gone too"

# 2. Over the version people have today.
rm -rf "$HOME/.regent"; pretend
REGENT_NO_LAUNCH=1 REGENT_NO_FFMPEG=1 ps 'irm https://raw.githubusercontent.com/Regent33/Regent/v0.1.6/scripts/install.ps1 | iex' | tail -3
says "old: 0.1.6 answers" "bread\|flour" "$HOME/.regent/bin/regent-cli.exe" ask "How do I bake my first loaf of bread?"
before=$(sha256sum < "$HOME/.regent/config.yaml")
install over "Set up Regent"; ps 'Stop-Process -Name regent-installer -Force -EA 0'
[ "$before" = "$(sha256sum < "$HOME/.regent/config.yaml")" ] && ok "over: the settings are as they were" || no "over: the settings changed"
works "$dir/bin" over
says "over: the old chat is there" "bread\|loaf" "$dir/bin/regent-cli.exe" sessions list
says "over: a new terminal gets the new one" "$version" ps '$env:Path=[Environment]::GetEnvironmentVariable("Path","Machine")+";"+[Environment]::GetEnvironmentVariable("Path","User"); regent --version'

# 3. A file is missing: Setup once more.
rm -f "$dir/bin/regent-deacon.exe"
install repair "Set up Regent"; ps 'Stop-Process -Name regent-installer -Force -EA 0'
works "$dir/bin" repair
remove last

# 4. A folder of his own, where only an administrator may write.
own='C:\Program Files\My Programs\Regent'; dir=$(cygpath -u "$own")
install own "Set up Regent" "$own"; works "$dir/bin" own
close_setup
says "own: Setup leaves nothing of itself" "^0" ps '(Get-ChildItem $env:TEMP -Recurse -Filter regent-installer.exe -EA 0 | Measure-Object).Count'
says "own: nor what its window kept" "^False" ps 'Test-Path "$env:LOCALAPPDATA\com.serveai.regent.setup"'
says "own: Setup isn't under Installed apps" "^False" ps 'Test-Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Regent Setup"'

# 5. The App is open: nothing is touched, and after closing it Setup goes on.
# A helper without a window is ended, for it can't be closed by a person.
named "$dir/app/Regent.exe"; rm -f "$dir/bin/regent-voice-server.exe"; named "$dir/bin/regent-voice-server.exe"; sleep 2
"$setup" & sleep 3
screens wait "Built to serve" 120 click "Set up Regent" wait "Free and open source" click Continue wait "Where should Regent go" click Install \
  wait "Close the App" 60 shot "$(pic open-1-said)" && ok "open: Setup says to close the App" || { no "open: Setup didn't say it"; stuck open; }
says "open: the App is left alone" "^1" ps '@(Get-Process Regent -EA 0).Count'
says "open: and so is what is installed" "$version" "$dir/bin/regent-cli.exe" --version
ps 'Stop-Process -Name Regent -Force'; sleep 3
screens click "Try again" wait "is ready" 240 && ok "open: it goes on once the App is closed" || { no "open: it doesn't go on"; stuck open-again; }
close_setup; works "$dir/bin" open

# 6. Into another folder, with accents: he moves, and what starts him follows.
was=$own own="$(cygpath -w "$LOCALAPPDATA")\\Zoë's Apps\\Regent"; old=$dir
echo keep > "$old/bin/mine.txt"; startup="$APPDATA/Microsoft/Windows/Start Menu/Programs/Startup/regent-gateway.cmd"
printf 'start "" "%s\\bin\\regent-gateway.exe" start\r\n' "$was" > "$startup"
WAS=$was ps 'Register-ScheduledTask -TaskName RegentDeacon -Action (New-ScheduledTaskAction -Execute "$env:WAS\bin\regent-deacon.exe" -Argument "cron") | Out-Null'
install moved "Set up Regent" "$own"; close_setup; dir=$(cygpath -u "$own")
gone "moved: the old folder" "$old"; works "$dir/bin" moved
says "moved: what else was in it came along" keep cat "$dir/bin/mine.txt"
says "moved: what starts at sign-in follows" "Zoë's Apps" cat "$startup"
export OWN=$own
says "moved: so does the scheduled task" "^True" ps '(Get-ScheduledTask RegentDeacon).Actions.Execute -eq "$env:OWN\bin\regent-deacon.exe"'
says "moved: PATH names the new one alone" "^1 True" ps '$p=@([Environment]::GetEnvironmentVariable("Path","User") -split ";" | ? { $_ -like "*\Regent\bin" }); "$($p.Count) $($p[0] -eq "$env:OWN\bin")"'
says "moved: the Start menu opens the new one" "^True" ps '(New-Object -ComObject WScript.Shell).CreateShortcut("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Regent.lnk").TargetPath -eq "$env:OWN\app\Regent.exe"'
says "moved: Installed apps knows where" "^True" ps '(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Regent).InstallLocation -eq $env:OWN'

# 7. The power went while one version took the place of the other. Setup finds
# the folder by itself, accents and all.
mv "$dir/bin" "$dir/bin.before-7"; mkdir "$dir/bin.new-7"; mkdir "$dir/bin"; cp "$dir/bin.before-7/regent-cli.exe" "$dir/bin/"
install broken "Set up Regent"; close_setup; works "$dir/bin" broken
says "broken: nothing half done is left" "^app bin uninstall.exe $" bash -c 'ls "$1" | tr "\n" " "' _ "$dir"
remove broken
gone "broken: what started at sign-in" "$startup"
says "broken: the scheduled task is gone" "^0" ps '@(Get-ScheduledTask RegentDeacon -EA 0).Count'
says "broken: nothing of the folder above is left behind" "^False" ps 'Test-Path "$env:OWN"'
taskkill //F //IM regent-voice-server.exe > /dev/null
finish
