// The small file that `regent` starts. versions/current holds one version number
// per line, the active one first, and the launcher starts that one. Without a
// usable number it starts the copy the installer put in bin.

/** In every launcher, and in no file the installers write. */
export const LAUNCHER_MARK = "Regent launcher";

// cmd.exe reads a running .cmd file piece by piece. When this file replaces the
// installer's regent.cmd while that one runs (it started `regent update`), cmd
// goes on at the old position in the new file. So everything after the first 21
// bytes is spaces, longer than any old file, and then the end of that old run.
const PADDING = " ".repeat(2_000);

// The program has to be the last command: any command after it, even `exit /b`,
// would make PowerShell and `cmd /c` see exit code 0.
export const windowsLauncher = `@echo off
goto run
${PADDING}
goto end
:here
set "REGENT_BIN=%~dp0"
exit /b
:run
rem ${LAUNCHER_MARK}. versions\\current names the version to start; regent update changes it.
setlocal
call :here
set "REGENT_V="
if exist "%REGENT_BIN%..\\versions\\current" for /f "usebackq delims=" %%v in ("%REGENT_BIN%..\\versions\\current") do if not defined REGENT_V (
  set "REGENT_V=%%v"
  for /f "delims=0123456789." %%x in ("%%v") do set "REGENT_V=none"
)
set "REGENT_CLI=%REGENT_BIN%regent-cli.exe"
if not defined REGENT_V goto start
if "%REGENT_V%"=="none" goto start
if not exist "%REGENT_BIN%..\\versions\\%REGENT_V%\\regent-cli.exe" goto gone
set "REGENT_CLI=%REGENT_BIN%..\\versions\\%REGENT_V%\\regent-cli.exe"
goto start
:gone
echo regent: version %REGENT_V% is missing, starting the first installed copy 1>&2
:start
"%REGENT_CLI%" %*
:end
`.replaceAll("\n", "\r\n");

export const posixLauncher = (root: string): string => `#!/bin/sh
# ${LAUNCHER_MARK}. versions/current names the version to start; regent update changes it.
root='${root.replaceAll("'", "'\\''")}'
version=
[ -r "$root/versions/current" ] && IFS= read -r version <"$root/versions/current"
case "$version" in
  '' | *[!0-9.]*) ;;
  *)
    [ -x "$root/versions/$version/regent-cli" ] && exec "$root/versions/$version/regent-cli" "$@"
    echo "regent: version $version is missing, starting the first installed copy" >&2 ;;
esac
exec "$root/bin/regent-cli" "$@"
`;
