#!/usr/bin/env python3
"""Tests for scripts/dev/export_failed_calls.py (stdlib only; run by CI's
`python -m unittest discover -s scripts/tests -p 'test_*.py'`)."""
from __future__ import annotations

import importlib.util
import io
import json
import sqlite3
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "export_failed_calls", HERE.parents[0] / "dev" / "export_failed_calls.py")
tool = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(tool)


def make_db(path: Path, rows: list[tuple]) -> None:
    db = sqlite3.connect(path)
    db.execute("CREATE TABLE messages (id INTEGER PRIMARY KEY AUTOINCREMENT, "
               "session_id TEXT, role TEXT, content TEXT, tool_call_id TEXT, "
               "tool_calls TEXT, tool_name TEXT)")
    db.executemany("INSERT INTO messages (session_id, role, content, tool_call_id, "
                   "tool_calls, tool_name) VALUES (?,?,?,?,?,?)", rows)
    db.commit()
    db.close()


def call(call_id: str, tool: str, args: dict) -> str:
    return json.dumps([{"id": call_id, "name": tool, "arguments": json.dumps(args)}])


class InsideCheckout(unittest.TestCase):
    def test_any_git_checkout_is_refused_not_just_this_one(self) -> None:
        with TemporaryDirectory() as root:
            sibling = Path(root) / "other-checkout"
            (sibling / ".git").mkdir(parents=True)
            self.assertTrue(tool.inside_git_checkout(sibling / "notes" / "out.jsonl"))
            self.assertFalse(tool.inside_git_checkout(Path(root) / "scratch" / "out.jsonl"))


class Export(unittest.TestCase):
    def test_a_call_id_reused_in_another_session_gets_its_own_result(self) -> None:
        # Two sessions, the same call id: one failed, one succeeded.
        with TemporaryDirectory() as root:
            path = Path(root) / "state.db"
            make_db(path, [
                ("s1", "assistant", None, None, call("call_1", "memory", {"content": "ok"}), None),
                ("s1", "tool", '{"ok":true}', "call_1", None, "memory"),
                ("s2", "assistant", None, None, call("call_1", "memory", {"content": "x"}), None),
                ("s2", "tool", '{"error":"nope"}', "call_1", None, "memory"),
            ])
            db = sqlite3.connect(path)
            sink = io.StringIO()
            self.assertEqual(tool.export_calls(db, sink), 1)
            db.close()
            self.assertIn('"content\\": \\"x\\"', sink.getvalue())


if __name__ == "__main__":
    unittest.main()
