# ADR-067: Big coding work gets a second look, and Regent a screen of its own

**Status:** accepted (2 January 2027; the owner wants to leave a big project to Regent and walk away) · `regent-code`,
`regent-deacon`, `regent-media`, `regent-tools`.

## Context

Regent, Claude Code and Codex each built the same spreadsheet program from one written order. Two judges who didn't know whose
was whose read the code and used the programs:

| | Claude Code | Regent | Codex |
|---|---|---|---|
| The program in use | 86 | 61 | 54 |
| Its code | 85 | 41 | 39 |

In Regent's record the reasons stand one under the other. In an empty folder he sent three helpers off at once to write parts of
one program, and needed three more rounds to make them fit. He called it done without opening its page. Everything he found
fine, he had written himself.

## Decision

- **Someone else tries big work first.** Once the tests are green and at least six files are new or changed, a fresh session
  looks at the work. It knows the order and not the writer. It can read, run things and use the page, and has no tool that
  changes a file. What it finds goes back to the writer once, and the tests run again.
- **A repair never costs the work.** If the repair leaves the tests red, the files go back to how they were before it, with the
  list of what was found in the report.
- **`try_page` is Regent's own screen.** It starts the project's server, opens the page in a browser that nobody sees, clicks,
  types, presses keys, changes to a phone's size or to the dark, opens a second window for a second person, and brings back
  pictures, errors and how long each step took. That browser reaches the one server it was given and nothing else on the
  computer.
- **The coding rules say how a new program begins:** one hand, the data and the interfaces first, then the thinnest path from end
  to end, and a check for every sentence of the order.

## What was tried and not taken

- **The check that jobs have** (ADR-062) for this. It reads what the tools returned, and nothing in there said that the page was
  never opened.
- **A reviewer that only reads the changes.** The worst faults of all three programs showed only in use.
- **A second look at everything.** It costs about as much as reading the work once more. For a small change the tests do.

## Consequences

- Big work takes longer and costs more, and comes out better. How much of each isn't measured yet: the same order has to run
  again with the new build.
- Work in a folder without git gets no second look: nothing says there how big it is.
- In the Linux sandbox a server has a network of its own. Regent takes the port outside, and the bridge brings its callers in once
  the server answers (`regent-sandbox/src/infra/serving.rs`). Nothing gets out that way. Ports below 1024 stay closed there.
- A page's libraries may come from the same few public places as in a film (`network.rs`).
