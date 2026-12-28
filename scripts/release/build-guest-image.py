#!/usr/bin/env python3
"""Assemble a local HCS test image offline. Never extract guest files onto the host.

Use a locally built static x86-64 regent-guest, the local WSL kernel, and the
owner-approved Alpine archive. This does not install or redistribute a kernel.
See https://docs.kernel.org/driver-api/early-userspace/buffer-format.html
"""
import argparse
import hashlib
import io
from pathlib import Path, PurePosixPath
import stat
import struct
import tarfile
import tempfile
import tomllib

MANIFEST = Path(__file__).resolve().parents[2] / "src/crates/regent-sandbox/assets/vm-manifest.toml"
MAX_BYTES = 64 * 1024 * 1024
MOUNTS = ("dev", "proc", "sys", "work", "tmp")


def alpine():
    with MANIFEST.open("rb") as file:
        return tomllib.load(file)["alpine"]


def verified(path, sha256, size=None):
    with path.open("rb") as file:
        data = file.read((size if size is not None else MAX_BYTES) + 1)
    if not data or len(data) > MAX_BYTES or (size is not None and len(data) != size):
        raise ValueError(f"Unexpected size for {path.name}")
    if hashlib.sha256(data).hexdigest() != sha256.lower():
        raise ValueError(f"Wrong SHA-256 for {path.name}")
    return data


def archive_name(raw):
    path = PurePosixPath(raw)
    if path.is_absolute() or ".." in path.parts or "\\" in raw or "\0" in raw:
        raise ValueError("Invalid archive path")
    return str(path)


def entries(data):
    files = {}
    size = 0
    with tarfile.open(mode="r|gz", fileobj=io.BytesIO(data)) as source:
        for entry in source:
            name = archive_name(entry.name)
            if name == "." and entry.isdir():
                continue
            if name in {".", "init", "TRAILER!!!"} or name in files or len(files) >= 10000:
                raise ValueError(f"Duplicate or reserved entry {name}")
            mode = entry.mode & 0o777
            if entry.isdir():
                record = (stat.S_IFDIR | mode, b"")
            elif entry.issym():
                record = (stat.S_IFLNK | 0o777, entry.linkname.encode())
            elif entry.islnk():
                record = files.get(archive_name(entry.linkname))
                if not record or not stat.S_ISREG(record[0]):
                    raise ValueError(f"Bad hard link {name}")
            elif entry.isreg() and 0 <= entry.size <= MAX_BYTES - size:
                record = (stat.S_IFREG | mode, source.extractfile(entry).read())
            else:
                raise ValueError(f"Unsupported archive entry {name}")
            size += len(record[1])
            if size > MAX_BYTES:
                raise ValueError("Root filesystem is too large")
            files[name] = record
    for name in MOUNTS:
        if not stat.S_ISDIR(files.setdefault(name, (stat.S_IFDIR | 0o755, b""))[0]):
            raise ValueError(f"Mount point {name} must be a directory")
    for name in list(files):
        for parent in PurePosixPath(name).parents:
            if str(parent) == ".":
                break
            ancestor = files.setdefault(str(parent), (stat.S_IFDIR | 0o755, b""))
            if not stat.S_ISDIR(ancestor[0]):
                raise ValueError(f"Non-directory ancestor of {name}")
    if "bin/sh" not in files:
        raise ValueError("Root filesystem lacks a shell")
    return files


def newc(data, guest):
    files = entries(data)
    # Without an explicit root, the WSL kernel leaves its initial tmpfs at
    # mode 01777. Limit writes at / to root even when the archive omits ".".
    files["."] = (stat.S_IFDIR | 0o755, b"")
    files["init"] = (stat.S_IFREG | 0o755, guest)
    buf = bytearray()

    def aligned(chunk):
        buf.extend(chunk)
        buf.extend(b"\0" * (-len(buf) % 4))

    # Parents precede their children. Use stable root ownership and timestamps.
    for ino, name in enumerate([*sorted(files), "TRAILER!!!"], start=1):
        mode, body = files.get(name, (0, b""))
        key = name.encode() + b"\0"
        fields = (ino, mode, 0, 0, 1, 0, len(body), 0, 0, 0, 0, len(key), 0)
        buf.extend(b"070701" + b"".join(b"%08x" % n for n in fields))
        aligned(key)
        aligned(body)
    return bytes(buf)


def require_guest(guest):
    if len(guest) < 64 or guest[:6] != b"\x7fELF\x02\x01":
        raise ValueError("Guest must be little-endian ELF64")
    kind, cpu = struct.unpack_from("<HH", guest, 16)
    offset = struct.unpack_from("<Q", guest, 32)[0]
    stride, count = struct.unpack_from("<HH", guest, 54)
    if (cpu != 62 or kind not in (2, 3) or stride != 56 or not count
            or offset + count * stride > len(guest)):
        raise ValueError("Expected a valid x86-64 program header table")
    kinds = {struct.unpack_from("<I", guest, offset + i * stride)[0] for i in range(count)}
    if 1 not in kinds or 3 in kinds:
        raise ValueError("Guest needs a load segment and no external interpreter")
    for header in range(offset, offset + count * stride, stride):
        segment, _, start, _, _, size = struct.unpack_from("<IIQQQQ", guest, header)
        if segment != 2:  # PT_DYNAMIC is also present in some static PIE binaries.
            continue
        if start + size > len(guest) or size % 16:
            raise ValueError("Invalid ELF dynamic table")
        for entry in range(start, start + size, 16):
            tag = struct.unpack_from("<Q", guest, entry)[0]
            if tag == 0:  # DT_NULL
                break
            if tag == 1:  # DT_NEEDED
                raise ValueError("Guest has external shared library dependencies")


def build(rootfs, guest, guest_hash, kernel, kernel_hash, out):
    pin = alpine()
    archive = verified(rootfs, pin["sha256"], pin["size"])
    init = verified(guest, guest_hash)
    require_guest(init)
    boot = verified(kernel, kernel_hash)
    if boot[0x202:0x206] != b"HdrS":
        raise ValueError("Expected a Linux x86 boot image")
    if out.exists():
        raise FileExistsError("Choose a new output directory")
    image = newc(archive, init)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        staging = Path(tmp) / "image"
        staging.mkdir()
        (staging / "kernel").write_bytes(boot)
        (staging / "initrd.img").write_bytes(image)
        staging.rename(out)
    for name, data in [("kernel", boot), ("initrd.img", image)]:
        print(f"{hashlib.sha256(data).hexdigest()}  {name}  ({len(data)} bytes)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("rootfs", "guest", "kernel", "out"):
        parser.add_argument("--" + arg, required=True, type=Path)
    parser.add_argument("--guest-hash", required=True)
    parser.add_argument("--kernel-hash", required=True)
    build(**vars(parser.parse_args()))
