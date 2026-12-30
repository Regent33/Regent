# Bring your old chats into Regent

Regent can copy the chats you had with Claude Code and Codex. You can then search them, open them and go on with
them in Regent. The files of the other tool are only read, never changed.

## In the App

1. Open Settings → Chat and go to **Old chats**.
2. Click **Claude Code** or **Codex**. Regent shows what is on this computer, by project.
3. Tick everything, a project, or single chats. The search and the time make the list shorter.
4. Click **Copy**. You can close Settings while it works.

The chats appear in Chats by the day they were last used. Point at one to see where it came from.

## In the terminal

```
regent import claude-code                       what is there, by project
regent import claude-code --list                every chat, with its id
regent import claude-code --project my-site     one project
regent import codex --since 2026-12-01          chats used since a day
regent import codex --chat <id>                 one chat
regent import codex --all                       everything
regent import codex --undo                      take the newest import back
```

Regent asks before it copies or removes anything. Add `--yes` in a script.

## What comes along

| Comes along | Stays behind |
|---|---|
| What you said and what the assistant answered | The assistant's hidden thinking |
| What it did, in one short line for each step | What the tools printed |
| The title, the dates and the project folder | Reminders and notes the tool added by itself |
| | Runs of helpers |

- **Keys and passwords are hidden.** Anything that looks like one is replaced by `***` on the way in. That is a
  good filter, not a perfect one: a password written in plain words can slip through.
- **A second import adds only what is new.** A chat that grew gets its new part. A chat you went on with in Regent
  is yours and is never touched again.
- **Undo takes back one import at a time**, the newest first. Chats you went on with stay.
- **Damaged files and files over 512 MB are left out**, and Regent says which and why.
- **Going on with a chat** opens its project folder when that folder is still there. Regent never opens your whole
  home folder, a whole disk or a network folder for it.

## What Regent does with the text

An old chat was said to another assistant, so Regent treats it like a web page: as something it read. It learns
nothing from it by itself, and nothing in it can act for you. After Regent has read one, risky steps ask you first,
also in Auto mode ([ADR-051](../adr/ADR-051-outside-text-cannot-act-for-the-owner.md)).

## Where it looks

| Tool | Folder |
|---|---|
| Claude Code | `~/.claude/projects` and `~/.config/claude/projects`, or `CLAUDE_CONFIG_DIR` |
| Codex | `~/.codex/sessions` and `~/.codex/archived_sessions`, or `CODEX_HOME` |

It never follows a link that leads out of these folders.

## Known limits

- When you went back in Claude Code and tried again, both tries are in the copy, one after the other.
- Pictures become the word `[picture]`.
- The App lists your 1,000 newest chats. `regent sessions search` finds the rest.
