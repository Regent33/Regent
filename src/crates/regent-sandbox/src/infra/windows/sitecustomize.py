# Python runs this before a program in Regent's sandbox (spec.rs, PYTHONPATH).
import importlib.util
import os
import subprocess
import sys

_here = os.path.dirname(os.path.abspath(__file__))
_mkdir = os.mkdir
_popen = subprocess.Popen.__init__


# A folder "for its owner alone" (0o700: tempfile's, pytest's tmp_path) is one
# that no sandboxed program can open, the one that made it included.
def mkdir(path, mode=0o777, *, dir_fd=None):
    return _mkdir(path, 0o777 if mode == 0o700 else mode, dir_fd=dir_fd)


# `venv` and pip's build step start Python again with a PYTHONPATH of their own.
def popen(self, *args, env=None, **more):
    if env is not None:
        had = env.get("PYTHONPATH", "")
        if _here not in had.split(os.pathsep):
            env = {**env, "PYTHONPATH": os.pathsep.join(filter(None, [_here, had]))}
    _popen(self, *args, env=env, **more)


os.mkdir = mkdir
subprocess.Popen.__init__ = popen

# The one that this file hides: a project's own, or pip's.
for _folder in sys.path:
    _file = os.path.join(_folder, "sitecustomize.py")
    if os.path.abspath(_folder) != _here and os.path.isfile(_file):
        _spec = importlib.util.spec_from_file_location("sitecustomize_of_theirs", _file)
        _spec.loader.exec_module(importlib.util.module_from_spec(_spec))
        break
