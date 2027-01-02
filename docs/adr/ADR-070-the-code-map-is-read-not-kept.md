# ADR-070: The map of the code is read, not kept

**Status:** accepted, 2 January 2027

## Context

In a big project Regent searched for words and read files until he understood enough. That costs a lot of tokens, and he still missed
who else used what he changed. Others build an index or a graph database of the code first (Graphify, SpannerCG). Such an index has to be
built, kept somewhere, and is wrong from the first edit until it is built again.

## Decision

- **`code_map` reads the files at the moment it is asked.** What was read stays in memory as long as the file's time and size are the
  same. Nothing is written to disk, nothing has to be installed, no server runs.
- **Declarations are found by patterns for each language,** not by a compiler. That misses rare ways of writing, and works in a
  project that doesn't build.
- **Ties come from names.** A file leans on another when it uses a name that is declared there and only there. Names that say nothing
  (`run`, `new`, `get`) make no tie, because they tied everything to everything.
- **Answers are short.** The whole of Regent, 4,565 files, is about 1,100 tokens. From there to a folder, to a file, to a name.

## Consequences

- It is a map, not a proof. Calls through text, reflection or generated code are not on it. The tests have the last word.
- Real language servers (types, safe renaming) can come later for what patterns can't see. They run a project's own code, so they
  have to run inside the sandbox.
- The saving in tokens is not measured on real work yet.
