# ADR-071: Programs in a project keep their rights

**Status:** accepted, 2 January 2027 · Windows only (`regent-sandbox`: `programs.rs`, `program_files.rs`, `watch.rs`)

## Context

The owner's rule: Regent or his sandbox never gets in the way of anything else on the computer.

The sandbox's commands run at Windows' Low level. So that they can write in a project, its folder wears Low as long as a sandbox holds it, and
every file in it inherits that. But Windows also starts a program at the level of its *file*. So each program in the folder ran with few
rights while the sandbox held it, whoever started it: an app that you had just built in your editor couldn't save its settings, and
what had to leave the sandbox with your yes ("run this test outside") was still held back.

The first part was known since 1 January. The answer then was to let the folder go a minute after the last command. That made the time shorter,
not the problem go away, and it cost a lot: taking a folder again takes up to a millisecond a file, so a project of 40,000 files cost 40 seconds
after every pause. The second part showed on the first day on which the engine's tests ran on GitHub's Windows.

## Decision

Measured with seven kinds of marks: none lets a Low command write to a file *and* starts that file with full rights. So programs are treated
on their own:

- **`.exe` and `.com` files wear no mark,** as anywhere else. Those that are there lose it when a sandbox takes the folder, and a watcher takes it from
  each new one at once, whether your editor or a command made it.
- **While a command runs, they wear Low again,** because a linker writes over the old program. Not those in `node_modules` and in Python's
  environments: nothing writes over what is installed. A command that still runs after ten minutes is a server, and then they lose it again.
- **Nothing outside the project is touched.** The file is opened without following a link, and Windows is asked where it really lies. Else a link
  called `x.exe` could take the lock off one of your keys.
- **The folder is held for half an hour again** instead of a minute, as on the other systems.
- **Nothing stays behind.** The mark is set as if it were inherited, so it goes with the folder's own, also after a crash.

## Consequences

- A command takes a little longer where there are many programs: 0.1 s more with 1,500 of them and a virus scanner. Only the 400 newest go low.
- What you start in the very moment in which one of Regent's commands runs is still low. It is seconds instead of hours.
- Two Regents (App and terminal) that build in the same folder at the same moment can take the mark from each other. That build then says
  "access denied", and works the next time.
- A program that a command built runs with your rights when *you* start it, like any program from a project. The low mark had been a protection
  nobody decided on, and it broke what people build.
