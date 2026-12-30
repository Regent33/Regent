"""Every program the engine starts on Windows says that it wants no console window.

The App gives the engine a hidden console, which its programs share. An engine
that the terminal started has none, and a program without the flag opens a black
window of its own on the user's screen.
"""

import pathlib
import re
import unittest

CRATES = pathlib.Path(__file__).parents[2] / "src" / "crates"
STARTS = re.compile(r"Command::new\(")
QUIET = re.compile(r"creation_flags|\bprep(are)?(_std|_tokio)?\(|backends::run_command\(")
# Linux, macOS or the virtual machine only, or a protocol library that Regent
# uses over the network and never to start a program.
ELSEWHERE = ("/linux/", "/macos/", "/bin/", "regent-orchustr-core/", "infra/memory.rs", "infra/nested/index.rs")


def loud():
    for file in sorted(CRATES.glob("*/src/**/*.rs")):
        name = file.relative_to(CRATES).as_posix()
        if "test" in name or any(part in name for part in ELSEWHERE):
            continue
        code = file.read_text("utf-8").split("\nmod tests {")[0]
        if STARTS.search(code) and not QUIET.search(code):
            yield name


class NoWindow(unittest.TestCase):
    def test_no_program_opens_a_console_window(self):
        self.assertEqual([], list(loud()))


if __name__ == "__main__":
    unittest.main()
