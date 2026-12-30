# Terminal app

The `regent` command lives in [`src/regent-cli/`](../../src/regent-cli/). It is TypeScript, runs on
[Bun](https://bun.sh) and draws its chat screen with Ink, which is React for the terminal.

It doesn't think for itself. It starts the engine and shows what the engine sends back, so
[build the engine](rust-cargo.md) first. The commands below run from `src/regent-cli/`.

## Run it from source

```bash
bun install                 # once, and after the packages change
bun run dev                 # open a chat
bun run dev voice status    # any other command: put it after "dev"
```

Your edits count the next time you start it. There is nothing to build in between.

## Check your work

```bash
bun run typecheck
bun run lint
bun run lint:fix            # repair what can be repaired, and sort imports
bun run compile
bun test
```

CI runs these on Linux and Windows. Compile before you test: the tests named `*.int.test.ts` start the
finished program, and some of them need the engine as well. Without those they are skipped.

To run part of the tests, give a folder: `bun test src/features/voice`.

## Install your build

```bash
bun run install-cli
```

This compiles everything into one program, `dist/regent-cli`, and puts a `regent` command on your computer
that points at it. The command goes in `~/.bun/bin` on Windows and in `~/.local/bin` on macOS and Linux.
To choose another folder, run `bun run link --dir <path>` after compiling.

The installed command is the compiled program. When you change the source, run `bun run compile` again.

## Folders

```text
src/
  main.tsx    where it starts
  app/        reads the command, holds the settings and list of commands, opens the chat screen
  features/   one folder per subject: chat, voice, keys, memory, library, sandbox and more
  shared/     used by many features: finding and calling the engine, colours, tables
```

A feature has up to four folders inside. `cli` holds its commands, `domain` its rules, `data` its calls to
the engine and `presentation` its screens. Most need only `cli`.

A new command needs three things: its own file in `features/<name>/cli/`, a `case` in `app/cli/router.ts`
to run it, and an entry in `app/config/commands/`. Help, completions and the welcome screen all read that
entry, and a test fails when the router and the entries disagree.

## It also draws documents

When Regent makes a PDF, a PowerPoint or a Word file, the engine starts this program with a hidden
command, `regent __render`. It sends one job in as JSON and gets the finished file back.

```mermaid
flowchart LR
    Engine --> Job["regent __render"]
    Job --> Lock["Locked page in Edge or Chrome"]
    Lock --> PDF
    Lock --> PPTX["PowerPoint file"]
    Lock --> Measured["Positions of everything on the page"]
    Measured --> Engine
```

- The page may repeat text from a website, so it is locked. No script of its own runs, and it can't load
  anything from the web or read a file. The rules are in `lockdown.ts`.
- For a PDF, the browser prints the page.
- For PowerPoint and Word, the browser lays the page out and `pageScript.ts` writes down where everything
  landed. PowerPoint is built here (`htmlDeck.ts`). For Word, the positions go back to the engine, which
  builds the file (`flow_docx.rs` in `regent-tools`).
- The `page*.ts` files run inside the page and are sent there as text, so they can't use anything from the
  file around them.

In a checkout with Bun installed, the engine runs this code straight from the source, so a change to the
renderer needs no compile. An installed Regent uses the `regent-cli` program beside the engine. You can
point it somewhere else with `REGENT_CLI_PATH`.
