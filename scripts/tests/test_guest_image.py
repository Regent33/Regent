"""Offline fixtures for the Windows VM test image. No mounts or downloads."""
import hashlib
import importlib.util
import io
from pathlib import Path
import stat
import tarfile
from tempfile import TemporaryDirectory
import unittest

SRC = Path(__file__).resolve().parents[1] / "release/build-guest-image.py"
spec = importlib.util.spec_from_file_location("guest_image", SRC)
image = importlib.util.module_from_spec(spec)
spec.loader.exec_module(image)


def archive(extra=()):
    stream = io.BytesIO()
    with tarfile.open(fileobj=stream, mode="w:gz") as tar:
        for name, item, value in [
            ("./", tarfile.DIRTYPE, ""),
            ("./bin/", tarfile.DIRTYPE, ""),
            ("./bin/busybox", tarfile.REGTYPE, "busybox"),
            ("./bin/sh", tarfile.SYMTYPE, "/bin/busybox"),
            *extra,
        ]:
            info = tarfile.TarInfo(name)
            info.type, info.mode = item, 0o755
            if info.isreg():
                info.size = len(value)
            else:
                info.linkname = value
            tar.addfile(info, io.BytesIO(value.encode()))
    return stream.getvalue()


def unpack(raw):
    # Independent reader for the kernel's newc format.
    files, pos = {}, 0
    while True:
        assert raw[pos:pos+6] == b"070701"
        fields = [int(raw[k:k+8], 16) for k in range(pos+6, pos+110, 8)]
        pos += 110
        name = raw[pos:pos+fields[11]-1].decode()
        pos = (pos + fields[11] + 3) & ~3
        if name == "TRAILER!!!":
            assert not any(raw[pos:])
            return files
        files[name] = (fields[1], raw[pos:pos+fields[6]])
        pos = (pos + fields[6] + 3) & ~3


class ImageTests(unittest.TestCase):
    def test_guest_is_the_only_init_and_shell_links_survive(self):
        data = archive([("bin/echo", tarfile.LNKTYPE, "./bin/busybox")])
        raw = image.newc(data, b"guest")
        self.assertEqual(raw, image.newc(data, b"guest"))
        files = unpack(raw)
        self.assertEqual(files["init"], (stat.S_IFREG | 0o755, b"guest"))
        self.assertEqual(files["bin/sh"][1], b"/bin/busybox")
        self.assertEqual(files["bin/echo"][1], b"busybox")
        for folder in ["dev", "proc", "sys", "work", "tmp"]:
            self.assertTrue(stat.S_ISDIR(files[folder][0]))

    def test_guest_root_is_explicit_and_only_owner_writable(self):
        files = unpack(image.newc(archive(), b"guest"))
        self.assertEqual(files.get("."), (stat.S_IFDIR | 0o755, b""))

    def test_rejects_overwrites_traversal_special_files_and_link_parents(self):
        for name, kind in [
            ("./init", tarfile.REGTYPE), ("../escape", tarfile.REGTYPE),
            ("/abs", tarfile.REGTYPE), ("./bin/busybox", tarfile.REGTYPE),
            ("bin/sh/child", tarfile.REGTYPE), ("tmp", tarfile.SYMTYPE),
            ("device", tarfile.CHRTYPE),
        ]:
            with self.subTest(name=name), self.assertRaises(ValueError):
                image.newc(archive([(name, kind, "test")]), b"guest")

    def test_bad_size_or_digest_is_refused_before_assembly(self):
        with TemporaryDirectory() as d:
            file = Path(d) / "local"
            file.write_bytes(b"abc")
            digest = hashlib.sha256(b"abc").hexdigest()
            self.assertEqual(image.verified(file, digest, 3), b"abc")
            for sha, size in [(digest, 4), ("0" * 64, 3), ("abcd", 3)]:
                with self.assertRaises(ValueError):
                    image.verified(file, sha, size)

    def test_pinned_linux_input_is_explicit(self):
        root = image.alpine()
        self.assertGreater(root["size"], 0)
        self.assertRegex(root["sha256"], r"^[0-9a-f]{64}$")
        self.assertTrue(root["url"].startswith("https://dl-cdn.alpinelinux.org/"))
        self.assertIn(root["version"], root["url"])

    def test_output_is_published_only_after_all_checks_pass(self):
        import struct
        from unittest.mock import patch

        with TemporaryDirectory() as d:
            root = Path(d)
            src, guest, kernel = [root / f for f in ("root.tgz", "agent", "linux")]
            out = root / "boot"
            data = archive()
            src.write_bytes(data)
            elf = bytearray(120)
            elf[:6] = b"\x7fELF\x02\x01"
            struct.pack_into("<HH", elf, 16, 3, 62)
            struct.pack_into("<Q", elf, 32, 64)
            struct.pack_into("<HHI", elf, 54, 56, 1, 0)
            struct.pack_into("<I", elf, 64, 1)
            guest.write_bytes(elf)
            kernel.write_bytes(bytes(0x202) + b"HdrS")

            def sha(file):
                return hashlib.sha256(file.read_bytes()).hexdigest()

            def build():
                image.build(src, guest, sha(guest), kernel, sha(kernel), out)

            pin = {"sha256": sha(src), "size": len(data)}
            with patch.object(image, "alpine", return_value=pin):
                src.write_bytes(data[:-1] + b"x")
                with self.assertRaisesRegex(ValueError, "SHA-256"):
                    build()
                self.assertFalse(out.exists())
                src.write_bytes(data)
                guest.write_bytes(b"invalid")
                with self.assertRaisesRegex(ValueError, "ELF"):
                    build()
                self.assertFalse(out.exists())
                guest.write_bytes(elf)
                build()
                self.assertEqual({p.name for p in out.iterdir()}, {"initrd.img", "kernel"})
                self.assertEqual(unpack((out / "initrd.img").read_bytes())["init"][1], elf)
                self.assertEqual((out / "kernel").read_bytes(), kernel.read_bytes())
                with self.assertRaises(FileExistsError):
                    build()

    def test_guest_rejects_runtime_linker_or_external_dependencies(self):
        import struct

        elf = bytearray(192)
        elf[:6] = b"\x7fELF\x02\x01"
        struct.pack_into("<HH", elf, 16, 3, 62)
        struct.pack_into("<Q", elf, 32, 64)
        struct.pack_into("<HH", elf, 54, 56, 2)
        struct.pack_into("<I", elf, 64, 1)
        struct.pack_into("<I", elf, 120, 3)
        with self.assertRaises(ValueError):
            image.require_guest(elf)
        struct.pack_into("<I", elf, 120, 2)
        struct.pack_into("<Q", elf, 128, 176)
        struct.pack_into("<Q", elf, 152, 16)
        struct.pack_into("<Q", elf, 176, 1)
        with self.assertRaises(ValueError):
            image.require_guest(elf)
        struct.pack_into("<Q", elf, 176, 0)
        image.require_guest(elf)
        struct.pack_into("<Q", elf, 152, 32)
        with self.assertRaises(ValueError):
            image.require_guest(elf)
