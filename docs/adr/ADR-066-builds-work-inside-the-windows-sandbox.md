# ADR-066: Builds work inside the Windows sandbox

**Status:** accepted (1 January 2027; the owner asked for a better sandbox and for work that needs nobody) · Windows only
(`regent-sandbox`, `infra/windows/`).

## Context

In the Windows sandbox one program couldn't start another and read what it says. So `node --test`, Vitest, Jest, Vite and
Cargo failed there, and half of a project's pytest tests with them. ADR-059 let builds leave the sandbox after one yes for
each project, which Auto mode may not give: work that ran alone could never test itself.

The reason: Windows lets three parties write to such a pipe, its owner, Windows itself and the Administrators. The sandbox's
token is checked twice for everything it writes, and the second time none of the three counted.

## Decision

- **The Administrators are a restricting SID of the token.** That adds nobody's rights: the first check still sees an
  ordinary person, for whom that group only denies. It lets the second check pass where Administrators may write.
- **What that would open is closed.** Measured with both tokens on the owner's computer, against every pipe, named object,
  desktop and process:
  - **Your screen.** Administrators may draw on your desktop and look at it. Every desktop now says no to sandboxes, those
    made later too (`screens.rs`). Where that can't be done, the token goes without the group, and builds stay as before.
  - **Another chat's folder.** Each token spells the number of its workspace, and a folder held for one says no to all
    others (`apart.rs`). Windows asks a file's own entries before what the file inherits, and some have one that lets the
    Administrators in. Once two projects are at work at the same time, those files get the "no" of their own
    (`own_rights.rs`). GitHub's Windows showed it, where every file of the tests was like that.
  - **`LocalLow`,** where games keep their saves, and its twin in the registry (`HKCU\Software\AppDataLow`): both say no to
    sandboxes. The registry was found by an independent security review of this change.
  - **Your programs** let in you and Windows, not the Administrators. Browsers at a low level stay out of reach.
- **Cargo's jobserver is Regent's.** Cargo would make one that its own children can't use (`jobserver.rs`).
- **Python's temp folders get ordinary rights in there** (`sitecustomize.py`): one "for its owner alone" shuts out every
  sandboxed program, the one that made it included.
- **A project's repository can be made and used in there** (2 January 2027, after a tester worked in it for an hour). A new
  `.git` stays when nothing in it can start a program: no hook, no setting that names one (`git_settings.rs`). A remote or a
  name added to an old one stays as well. The state of a merge, rebase or bisect is data, so the next command goes on with it.
  A link left in `.git`, through which your own git would write somewhere else, is taken out.
- **Builds run inside first.** The question of ADR-059 comes only when the sandbox stopped one.

## What was tried and not taken

- **Your own account as the restricting SID.** Builds work, and a command could change 30 of your running programs.
- **A level of its own, below the lowest.** Nothing with a window part starts there, Node and Python included.
- **A token that is checked twice for reading and deleting too.** PowerShell doesn't start.

## Consequences

- A project's tests run without a question, so work that runs alone can check itself.
- A "no" for a SID that no account has stands in the rights of `LocalLow` and its registry key from then on, and of your
  desktops until you sign out. It stops nobody else. `regent sandbox unlabel` takes it from the first two.
- Windows doesn't ask the second check about deleting. So a command can delete files in the few places that are open to
  programs at a low level, such as `LocalLow`. That was so before, and a test found it now.
- A file that gets an entry of its own while two projects are at work isn't looked at again, nor is one whose rights you may
  not change. A second Regent home isn't known to the first.
- A command can make named objects, as every program of yours can. Before, it couldn't. It could take a name that another
  program looks for.
- Browsers talk to their helpers through pipes that let Administrators in. All that were found were taken already, and a
  taken one lets nobody else in. In the moment a helper starts, a command could get in between.
- Windows' own encryption refuses every restricted token, before this change too. So `curl.exe`, PowerShell, .NET and
  Cargo open no https address in there. Node, Python and git bring their own.
- On a second drive people lack the right to delete other people's files in a folder. Protected files are refused outright
  there, where elsewhere they are put back. Git's settings are compared word for word instead, so they can change there too.
- The list of an unfinished rebase can hold orders to run. They run when somebody continues that rebase, so look at it first if
  it isn't yours.
- Git's own `sh` doesn't start in there, so a clone of a repository on this computer, and hooks, don't work. Regent is told.
