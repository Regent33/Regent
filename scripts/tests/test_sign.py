#!/usr/bin/env python3
"""scripts/release/sign.sh with a key made for the test. What it writes is
checked by OpenSSL here, and by Regent's own check in signature.test.ts."""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPT = Path(__file__).resolve().parents[1] / "release" / "sign.sh"


def _bash() -> str | None:
    """Git's, on Windows: the one in System32 belongs to WSL."""
    git = shutil.which("git")
    beside = Path(git).resolve().parents[1] / "bin" / "bash.exe" if git else None
    return str(beside) if os.name == "nt" and beside and beside.exists() else shutil.which("bash")


BASH = _bash()


def _run(script: str, folder: Path, **env: str) -> subprocess.CompletedProcess:
    return subprocess.run([BASH, "-c", script], cwd=folder, env={**os.environ, **env}, capture_output=True, text=True)


@unittest.skipUnless(BASH, "needs bash and openssl")
class SignTests(unittest.TestCase):
    def setUp(self):
        self._dir = TemporaryDirectory()
        self.addCleanup(self._dir.cleanup)
        self.dir = Path(self._dir.name)
        (self.dir / "list.json").write_bytes(b'{"schema": 1}\n')

    def _new_key(self, name: str) -> tuple[str, str]:
        """The private half as text, and the public half as Regent keeps it."""
        made = _run(f"openssl genpkey -algorithm ed25519 -out {name} && openssl pkey -in {name} -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \\n'", self.dir)
        self.assertEqual(made.returncode, 0, made.stderr)
        return (self.dir / name).read_text(), made.stdout.strip()

    def _sign(self, own: str | None, *public: str) -> subprocess.CompletedProcess:
        known = [{"id": f"k{i}", "public": key} for i, key in enumerate(public)]
        (self.dir / "signers.json").write_text(json.dumps(known, indent=2))
        env = {"REGENT_SIGNERS": "signers.json"} | ({"REGENT_SIGNING_KEY": own} if own else {})
        return _run(f"bash '{SCRIPT.as_posix()}' list.json", self.dir, **env)

    def test_signs_with_the_newest_key_and_checks_it(self):
        (_, old), (own, new) = self._new_key("a"), self._new_key("b")
        done = self._sign(own, old, new)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertRegex((self.dir / "list.json.sig").read_text(), r"^[0-9a-f]{128}\n$")
        self.assertNotIn("PRIVATE", done.stdout + done.stderr)

    def test_a_key_regent_does_not_know_stops_the_release(self):
        (own, _), (_, known) = self._new_key("a"), self._new_key("b")
        done = self._sign(own, known)
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("isn't the one Regent knows", done.stderr)
        self.assertFalse((self.dir / "list.json.sig").exists())

    def test_a_missing_key_stops_the_release_once_there_is_one(self):
        _, known = self._new_key("a")
        self.assertNotEqual(self._sign(None, known).returncode, 0)

    def test_does_nothing_before_the_first_key(self):
        done = self._sign(None)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertFalse((self.dir / "list.json.sig").exists())


if __name__ == "__main__":
    unittest.main()
