# ADR-069: A project says how it is worked on

**Status:** accepted, 2 January 2027

## Context

Regent read `AGENTS.md` or `CLAUDE.md` in the folder he was started in, and nothing above or below it. In a repository with several
parts the rules of a part were never seen. There was no place for what is meant for Regent alone, and no way for a project to
bring its own commands. What he had learned about a project was gone in the next session, or stood in the memory that goes into
every chat.

## Decision

- **The files other agents know come first.** `AGENTS.md`, else `CLAUDE.md`; then `REGENT.md` or `.regent/REGENT.md`, which has the last
  word. From the repository's top down to the folder, and those of another part once, when a file there is read.
- **A project's commands are files:** `.regent/commands/<name>.md` and `.regent/skills/<name>/SKILL.md`, and the same folders of `.claude` and
  `.agents`. The model is told which file was called, and reads it like any other file. The words of a cloned repository never
  arrive as if the person had typed them.
- **Notes about a project are a shelf of their own in the memory,** 2,000 letters each, named after the repository's top folder. A
  second worktree is the same project. They go along only in sessions of that project. The folder comes from the session and
  never from the model, so notes can't be put into somebody else's project.
- **No rights come from a project.** None of these files can change what Regent asks, or what the sandbox lets through.

## Consequences

- Hooks (programs that a project has run at certain moments) are not part of this. They are rights, and need the owner's word.
- A command that has the name of one of Regent's own can't be reached.
