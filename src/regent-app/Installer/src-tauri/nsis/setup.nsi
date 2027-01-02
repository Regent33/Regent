; The Setup file people download (ADR-063). It installs nothing itself: it unpacks
; Regent Setup into a temporary folder, opens it, and tidies up once it is closed.
; Tauri's own template asks where to put *Setup*, without the rights to write to
; Program Files: a custom folder left a dead shortcut, and no Regent at all.
Unicode {{unicode}}
ManifestDPIAware true
; Nearly all of it is packed already, and this unpacks faster than lzma.
SetCompressor zlib

Name "{{product_name}}"
Caption "{{product_name}}"
OutFile "{{out_file}}"
Icon "{{installer_icon}}"
BrandingText " "
; Regent Setup asks for administrator rights itself, and works without them.
RequestExecutionLevel user
ShowInstDetails nevershow
AutoCloseWindow true

VIProductVersion "{{version_with_build}}"
VIAddVersionKey "ProductName" "{{product_name}}"
VIAddVersionKey "FileDescription" "{{product_name}}"
VIAddVersionKey "LegalCopyright" "{{copyright}}"
VIAddVersionKey "FileVersion" "{{version}}"
VIAddVersionKey "ProductVersion" "{{version}}"

!define WEBVIEW2 "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define OLD_ENTRY "Software\Microsoft\Windows\CurrentVersion\Uninstall\{{product_name}}"

Page instfiles

; A second double-click, because nothing seemed to happen yet.
Function .onInit
  System::Call 'kernel32::CreateMutexW(p 0, i 0, w "RegentSetupIsOpen") p .r0 ?e'
  Pop $1
  StrCmp $1 183 0 first
  FindWindow $0 "" "{{product_name}}"
  IntCmp $0 0 +2
  System::Call 'user32::SetForegroundWindow(p r0)'
  Abort
first:
FunctionEnd

Section
  InitPluginsDir
  SetOutPath "$PLUGINSDIR"
  File "/oname=regent-installer.exe" "{{main_binary_path}}"
  {{#each resources_dirs}}
  CreateDirectory "$PLUGINSDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
  File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; The window is a web page. Windows 11 has what it needs, an old 10 may not.
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW2}" "pv"
  StrCmp $0 "" 0 has_webview
  ReadRegStr $0 HKCU "SOFTWARE\${WEBVIEW2}" "pv"
  StrCmp $0 "" 0 has_webview
  File "/oname=webview2.exe" "{{webview2_bootstrapper_path}}"
  ExecWait '"$PLUGINSDIR\webview2.exe" /silent /install'
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW2}" "pv"
  StrCmp $0 "" 0 has_webview
  ReadRegStr $0 HKCU "SOFTWARE\${WEBVIEW2}" "pv"
  StrCmp $0 "" 0 has_webview
  MessageBox MB_OK|MB_ICONEXCLAMATION "Regent's windows need Microsoft Edge WebView2, and Windows could not get it. Connect this computer to the internet and open Setup again."
  Quit
has_webview:

  ; What a Setup up to 0.2.1 left when it could not write to the folder it was
  ; given: an entry and two shortcuts to a program that isn't there.
  ReadRegStr $0 HKCU "${OLD_ENTRY}" "UninstallString"
  StrCmp $0 "" old_done
  StrCpy $1 $0 1
  StrCmp $1 '"' 0 +2
  StrCpy $0 $0 -1 1
  IfFileExists "$0" old_done
  DeleteRegKey HKCU "${OLD_ENTRY}"
  Delete "$DESKTOP\{{product_name}}.lnk"
  Delete "$SMPROGRAMS\{{product_name}}.lnk"
old_done:

  HideWindow
  ExecWait '"$PLUGINSDIR\regent-installer.exe"'
  ; With administrator rights a second copy goes on after the first has ended.
  ; Windows doesn't let go of a program's file while it runs.
still_open:
  Delete "$PLUGINSDIR\regent-installer.exe"
  IfFileExists "$PLUGINSDIR\regent-installer.exe" 0 closed
  Sleep 500
  Goto still_open
closed:
  ; What its window kept (40 MB). Its helpers end a moment after it.
  Sleep 1000
  RMDir /r "$LOCALAPPDATA\com.serveai.regent.setup"
  SetOutPath "$TEMP"
SectionEnd