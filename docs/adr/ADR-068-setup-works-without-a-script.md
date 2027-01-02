# ADR-068: Setup works without a script

**Status:** accepted, 2 January 2027

## Context

On Windows, Regent Setup unpacked `install.ps1` into the temp folder and let PowerShell run it. On 2 January 2027 McAfee removed that
script the moment it started (`Real Protect-PSL`, a guess from how it behaves). The same file had passed the day before. It was
harmless, but it does what attacks do: a hidden script from the temp folder that ends programs and replaces files. Whoever has such
a scanner could not install Regent, and neither could somebody whose company doesn't allow PowerShell.

## Decision

- **Setup does all of it itself on Windows:** unpacking, replacing, PATH, shortcuts, the entry under Installed apps, asking for
  administrator rights. The scanner stays on and looks at Setup like at any program. Nothing is hidden from it.
- **All or nothing.** The new `bin` is unpacked beside the old one and takes its place at the end. A Setup that was broken off is put
  right by the next one. Its window can't be closed while files move.
- **Programs are ended by where they lie, never by their name alone.** Removing Regent ended every `Regent.exe`, whoever's it was.
- **No administrator, no question.** Somebody who isn't one had to type another account's password, and Regent then went into that
  account. Now he goes into their own folder without asking.
- **Another folder means moving.** What lies beside him comes along, what starts him at sign-in follows, and the old folder goes.

## Consequences

- macOS and Linux keep `install.sh`, which nobody has objected to.
- The one-line install for the terminal is still a script, and McAfee may stop that one too.
- PowerShell is left in two places that Setup can do without: the scheduled task, and deleting the uninstaller's own file.
- There is no silent installation. Who needs one takes the one-line install.
