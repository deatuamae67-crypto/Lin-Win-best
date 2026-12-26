"""Opt-in QEMU tests. Each operation boots a separate Linux VM."""
import codecs
import hashlib
import os
from pathlib import Path
import tempfile
import unittest

from tools import linux_document as guest


@unittest.skipUnless(os.environ.get("LINWIN_DOCUMENT_VM") == "1", "requires the Linux VM inputs")
class LinuxVmTests(unittest.TestCase):
    def test_guest_operations(self):
        kernel, helper, busybox = (Path(os.environ[name]) for name in ("KERNEL", "HELPER", "BUSYBOX"))
        raw = "AbC Água\r\n123\nfinal".encode()
        cases = {
            "unix-text": ("Olá\r\nTerra\n水".encode("utf-16"), "Olá\nTerra\n水".encode()),
            "windows-text": (raw, codecs.BOM_UTF8 + "AbC Água\r\n123\r\nfinal".encode()),
            "lines": (raw, b"2\n"),
            "bytes": (raw, str(len(raw)).encode() + b"\n"),
            "sha256": (raw, hashlib.sha256(raw).hexdigest().encode() + b"  -\n"),
            "lowercase": (raw, "abc Água\r\n123\nfinal".encode()),
            "uppercase": (raw, "ABC ÁGUA\r\n123\nFINAL".encode()),
        }
        self.assertEqual(set(cases), set(guest.OPERATIONS))
        with tempfile.TemporaryDirectory() as work:
            source = Path(work) / "input.txt"
            for op, (data, expected) in cases.items():
                with self.subTest(operation=op):
                    dest = Path(work) / op
                    source.write_bytes(data)
                    job = guest.execute(kernel, busybox, helper, source, dest, op)
                    self.assertNotEqual(job, 0)
                    self.assertEqual(source.read_bytes(), data)
                    self.assertEqual(dest.read_bytes(), expected)
