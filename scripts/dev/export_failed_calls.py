#!/usr/bin/env python3
"""Export recorded `memory` / `update_persona` calls that went wrong (A3/A4).

Reads Regent's state.db READ-ONLY and writes one `{"tool", "arguments"}` JSON
object per line, the arguments verbatim, for
`src/crates/regent-tools/tests/replay_failed_calls.rs`. The export holds the
owner's own words: write it to a scratch folder. The script refuses a path
inside any git checkout (this repo and its public sibling are both public).

A call is exported when its recorded result was an error, or when it carried
no payload (memory without `content`, update_persona without `text`): that
second filter catches the empty appends that returned success and the empty
sets that wiped a section, which an error filter alone misses.

Usage: python scripts/dev/export_failed_calls.py OUT.jsonl [--db state.db]
  --db defaults to $REGENT_HOME/state.db, else ~/.regent/state.db.
"""
from __future__ import annotations

import argparse
import json
import os
import sqlite3
import sys
from pathlib import Path

PAYLOAD = {"memory": "content", "update_persona": "text"}


def inside_git_checkout(path: Path) -> bool:
    """Whether `path` sits in ANY git working tree (walks up looking for .git).

    Refusing only this checkout let the export land in the sibling public one."""
    return any((folder / ".git").exists() for folder in [path, *path.parents])


def default_db() -> Path:
    home = os.environ.get("REGENT_HOME") or str(Path.home() / ".regent")
    return Path(home) / "state.db"


def went_wrong(tool: str, arguments: str, result: str) -> bool:
    if '"error"' in result:
        return True
    try:
        args = json.loads(arguments)
    except ValueError:
        return True
    payload = args.get(PAYLOAD[tool]) if isinstance(args, dict) else None
    return not (isinstance(payload, str) and payload.strip())


def export_calls(db: sqlite3.Connection, sink) -> int:
    """Write the calls that went wrong to `sink`; returns how many.

    A result is matched to its call by (session_id, tool_call_id): call ids are
    only unique within a session, so keying by id alone could pair a call with
    another session's result."""
    holes = ",".join("?" * len(PAYLOAD))
    results = {(session, call_id): content for session, call_id, content in db.execute(
        f"SELECT session_id, tool_call_id, content FROM messages "
        f"WHERE role = 'tool' AND tool_name IN ({holes})", tuple(PAYLOAD))}
    exported = 0
    rows = db.execute("SELECT session_id, tool_calls FROM messages "
                      "WHERE tool_calls IS NOT NULL ORDER BY id")
    for session, raw in rows:
        try:
            calls = json.loads(raw)
        except ValueError:
            continue
        for call in calls if isinstance(calls, list) else []:
            tool = call.get("name")
            if tool not in PAYLOAD:
                continue
            arguments = call.get("arguments") or ""
            result = results.get((session, call.get("id"))) or ""
            if went_wrong(tool, arguments, result):
                record = {"tool": tool, "arguments": arguments}
                sink.write(json.dumps(record, ensure_ascii=False) + "\n")
                exported += 1
    return exported


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("out", type=Path, help="JSONL to write (a scratch path)")
    parser.add_argument("--db", type=Path, default=default_db())
    args = parser.parse_args()

    out = args.out.resolve()
    if inside_git_checkout(out):
        print(f"refusing to write inside a git checkout ({out}): the export holds "
              "the owner's words and a checkout is public", file=sys.stderr)
        return 2
    # mode=ro: the owner's database is read, never written.
    db = sqlite3.connect(args.db.resolve().as_uri() + "?mode=ro", uri=True)
    with out.open("w", encoding="utf-8") as sink:
        exported = export_calls(db, sink)
    db.close()
    print(f"exported {exported} calls to {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
