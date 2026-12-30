# Using Regent from the terminal

What to type, what you get back, and how to see whether something is wrong. Parts 1 to 6 are
for everybody. Parts 7 to 10 are for people who use Regent in scripts or work on its code.

Looking for one command? See [commands](commands.md). For settings in the environment, see
[environment variables](env-vars.md).

## Two programs

You type `regent`. It starts a second program, the engine (`regent-deacon`), which talks to the
AI model, runs tools and saves your chats. The engine starts and stops by itself.

Error messages call it "the deacon". If a message says the deacon is missing, the install isn't
complete.

```mermaid
flowchart LR
  Y["You type a command"] --> R["regent"]
  R <--> D["The engine<br/>regent-deacon"]
  D <--> M["The AI model"]
  D <--> F["Your files<br/>and commands"]
  D --> H["~/.regent<br/>chats, memory, settings"]
```

## 1. Two ways to use it

```bash
regent                            # open the chat
regent ask "what is this repo"    # one question, one answer, done
```

Use `regent` for a conversation. Use `regent ask` when you want one answer, or in a script.

The chat needs a real terminal where you can press keys. If you pipe text into it, it stops and
tells you what to use:

```text
$ echo hi | regent
✗ regent chat needs an interactive terminal — stdin is not a terminal.

  One question, one answer:  regent ask "<question>"  (or pipe it in)
  For a scripted task use:   regent code "<task>"
  Misdetected terminal? Set REGENT_FORCE_TTY=1.
```

Some terminals, such as Git Bash, tmux and mintty, can report that they aren't one. If you see
this message in a normal terminal, override it:

```bash
REGENT_FORCE_TTY=1 regent
```

## 2. Asking one question

```bash
regent ask "what changed in this repo today"
echo "summarise this" | regent ask
```

| Option | What it does |
|---|---|
| `-c` | go on with the last conversation |
| `--session <id>` | go on with a certain conversation |
| `--yes` | allow the actions that Regent would otherwise refuse (see below) |
| `--timeout 60` | give up after 60 seconds |
| `--json`, `--events` | output for programs (see part 7) |

The answer goes to the normal output. Everything else, such as the `session ...` line, goes to
the error output. So this saves the answer alone:

```bash
answer=$(regent ask "one line summary" 2>/dev/null)
```

### What `--yes` does

Nobody is there to press a button during `regent ask`. So an action that needs your approval is
refused, and Regent goes on without it:

```text
$ regent ask "delete the build directory"
denied: terminal (rm -rf build) — pass --yes to allow it
```

With `--yes` those actions are allowed. Spending money is still refused.

Leaving out `--yes` doesn't make Regent read-only. The approval check looks at dangerous
commands, the screen and connectors. Writing and editing ordinary files in the folder you started in
needs no approval, so `regent ask` can change files there. To be safe, run it in a copy of your
project. The [approval map](../audits/approval-sandbox-boundary-2026-07-31.md) lists what is
checked, as of July 2026.

## 3. Changing settings

Settings are in `~/.regent/config.yaml`. You don't have to open that file:

```bash
regent config list                                # what you changed
regent config list --all                          # everything you can change
regent model set anthropic/claude-sonnet-5-5
regent config unset model.default                 # back to the default
regent config validate                            # is the file all right?
```

A change is checked before it is saved. If you make a typo, nothing is written:

```text
$ regent config set moddel.default x
✗ rejected — this would break config.yaml: unknown field `moddel`, expected one of ...
```

Two programs that change settings at the same time take turns, and a change is never saved
halfway. That goes for every command that changes a setting, and for the App's Settings.

### When a broken settings file stops Regent

`regent config` works even if Regent won't start. There are two cases.

Regent doesn't know a setting, mostly because of a typo. Remove it:

```text
$ regent config validate
✗ config.yaml did not validate: model: unknown field `defalut`, expected one of `default`, ...
  `regent config unset <key>` removes an offending key
$ regent config unset model.defalut
```

Or the file itself is damaged, for example by a missing quote:

```text
✗ config.yaml is not valid YAML and was left untouched: ... at line 4 column 1 ...
  it has to be fixed by hand before any key can be set
```

Open it in a text editor and look near the line it names. Regent never overwrites a settings
file it can't read.

## 4. Is it working?

```bash
regent doctor      # is everything in place?
regent security    # what may Regent do right now?
```

Both mark each line: `✓` is fine, `!` is worth a look, `✗` is a problem. `regent security` looks
at the whole situation. A web listener that only your own computer can reach, with a password, is
fine. One that is open to the network without a password gets a `✗`.

Add `--json` to use the result in a script. `regent doctor --strict` also fails on `!` lines.

While you chat, the bar at the bottom warns you if a safety setting is off, for example
`⚠ auto-approve`.

## 5. Typing in the chat

| Key | What it does |
|---|---|
| `enter` | send |
| `alt+enter` or `shift+enter` | new line. Some terminals don't pass on `shift+enter` |
| `↑` `↓` | move a line, or bring back earlier messages |
| `←` `→`, `ctrl+←` `ctrl+→` | move a character, or a word |
| `home` or `ctrl+a`, `end` or `ctrl+e` | start or end of the line |
| `ctrl+w` | delete the word before the cursor |
| `ctrl+u`, `ctrl+k` | delete to the start or the end of the line |
| `/` | choose a command: arrows to select, tab to fill in, enter to run |
| `?` on an empty line | show these keys |
| `ctrl+c` | stop Regent. Twice: quit |

You can paste many lines at once. They arrive as one message.

The commands you can type in a chat are [listed here](commands.md#only-inside-a-chat).

## 6. Let your shell finish commands

```bash
regent completions bash > /etc/bash_completion.d/regent
regent completions zsh  > ~/.zsh/completions/_regent
regent completions fish > ~/.config/fish/completions/regent.fish
regent completions powershell | Out-String | Invoke-Expression
```

After that, the tab key finishes `regent` commands for you.

## 7. Using `regent ask` in a script

`--json` prints one JSON object when the run is over:

```json
{
  "type": "run.completed",
  "schema_version": 1,
  "status": "completed",
  "answer_complete": true,
  "denied_approvals": 0,
  "tool_calls": 0,
  "run_id": "run_c4a8b82a76374f4f",
  "session_id": "sess_55cbea96d2bf47abbfe2c40c46133b97",
  "answer": "JSON OK"
}
```

`--events` prints one JSON object per line while the run goes on. The first is `run.started`, the
last is `run.completed`. You can't use both options together.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | finished |
| `1` | something failed |
| `2` | the command was wrong: an unknown option, no question, or a question given twice |
| `3` | a limit stopped it, such as `--timeout` |
| `4` | something is missing: no engine, or the conversation doesn't open |
| `130` | interrupted |

A run that breaks off ends with `1`, even if it already printed part of an answer.

A refused action isn't a failure. The run can still end with `0`, so read `denied_approvals` in the
last JSON object to see whether something was refused.

## 8. Changing settings from a script

The engine has its own settings commands. They need nothing else to be running:

```bash
regent-deacon config describe   # every setting: type, default, value, and where it came from
regent-deacon config validate
regent-deacon config set model.provider '"ollama"' model.default '"llama3.2"'
regent-deacon config unset model.default
```

Values are JSON, so text needs quotes inside the quotes. You can set several at once. If one is
refused, none is saved.

`describe` has a `file` field: `ok`, `missing` or `malformed`. Check it first. If the file is
malformed, the values you see are the defaults and not what the user chose.

## 9. Checking a build by hand

How to build and run the tests is in the [terminal app guide](../development/typescript-cli.md).
This is a quick check of the finished program. It uses a throwaway home, so your own settings
stay out of it:

```bash
export REGENT_HOME=$(mktemp -d)
touch "$REGENT_HOME/.setup-done"     # skip the setup questions

# Exit codes
regent --version;            echo "expect 0: $?"
regent nosuchcmd;            echo "expect 2: $?"
regent --nosuchopt;          echo "expect 2: $?"
regent --profile --help;     echo "expect 2: $?"     # not a profile called --help
echo hi | regent;            echo "expect 2: $?"     # must not hang

# A typo is never saved
printf 'model:\n  default: claude-sonnet-5-5\n' > "$REGENT_HOME/config.yaml"
regent config set moddel.default x;  echo "expect 2: $?"
cat "$REGENT_HOME/config.yaml"       # unchanged

# A setting Regent doesn't know can be removed
printf 'model:\n  defalut: typo\n' > "$REGENT_HOME/config.yaml"
regent config validate;              echo "expect 1: $?"
regent config unset model.defalut;   echo "expect 0: $?"
regent config validate;              echo "expect 0: $?"

# A damaged file is never rewritten
printf 'model:\n  default: "unclosed\n  bad: [\n' > "$REGENT_HOME/config.yaml"
before=$(md5sum "$REGENT_HOME/config.yaml")
regent config set model.default x;   echo "expect 1: $?"
regent tools disable weather;        echo "expect 1: $?"
regent setup --provider ollama --model m; echo "expect 1: $?"
[ "$before" = "$(md5sum "$REGENT_HOME/config.yaml")" ] && echo "file untouched"

# Completions are valid bash
regent completions bash | bash -n - && echo "syntax fine"
```

Every line gave the expected result in version 0.2.0. In PowerShell, use `$LASTEXITCODE` for `$?`
and `Get-FileHash` for `md5sum`.

These tests guard the behaviour described on this page:

| Test | What it protects |
|---|---|
| `src/regent-cli/src/app/cli/cli.int.test.ts` | exit codes and the no-terminal message, in the compiled program |
| `src/regent-cli/src/app/config/commandSpec.test.ts` | the command list and the real commands are the same |
| `src/regent-cli/src/features/chat/domain/composer.test.ts` | keys and pasting |
| `src/regent-cli/src/features/ask/domain/askRun.test.ts` | exit codes and the last event of `regent ask` |
| `src/regent-cli/src/features/setup/cli/setupCommand.int.test.ts` | setup, also with a damaged settings file |
| `src/crates/regent-deacon/src/infra/tests/config_offline.rs` | changing settings without a running engine |
| `src/crates/regent-tools/tests/approval_coverage.rs` | whether each tool asks for approval is written down |

## 10. What isn't there yet

- A read-only mode. Leaving out `--yes` doesn't stop Regent from writing files.
- `regent ask --max-turns`, `--max-tool-calls` and `--policy`.
- `regent config edit` and `config restore`.
- Separate runs in one conversation. If two `-c` or `--session` runs use the same conversation,
  stopping one stops what that conversation is doing. `run_id` names the command you typed, not
  the turn.
