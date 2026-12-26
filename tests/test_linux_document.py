import codecs
import gzip
import hashlib
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

from tools import linux_document as guest


class LinuxDocumentTests(unittest.TestCase):
    def test_request_is_a_single_allowlisted_operation(self):
        frame = guest.request(9, "bytes")
        self.assertEqual(struct.unpack_from("<IBQH", frame), (len(frame)-4, 1, 9, 2))
        self.assertEqual(frame[15:], b"\x07\0\0\0/bin/wc\x02\0\0\0-c")
        with self.assertRaises(KeyError):
            guest.request(9, "shell")

    def test_wrong_job_duplicate_truncated_or_failed(self):
        ok = struct.pack("<IBQiII", 23, 1, 9, 0, 2, 0) + b"2\n"
        self.assertEqual(guest.response(9, ok), b"2\n")
        for job, data in [(8, ok), (9, ok+ok), (9, ok[:-1]), (9, b""),
                          (9, struct.pack("<IBQiII", 21, 1, 9, 1, 0, 0))]:
            with self.assertRaises(ValueError):
                guest.response(job, data)

    def test_archive_has_one_document_and_fixed_paths(self):
        body = gzip.decompress(guest.initramfs(b"bb", b"helper", b"only-this-file", b"req"))
        self.assertEqual(body.count(b"only-this-file"), 1)
        self.assertIn(b"dev/ttyS1\0", body)
        self.assertIn(b"TRAILER!!!\0", body)
        with self.assertRaises(ValueError):
            guest.initramfs(b"", b"", b"a"*(guest.LIMIT+1), b"")

    def test_refuse_existing_output_and_unknown_kernel_before_vm(self):
        with tempfile.TemporaryDirectory() as work, patch("subprocess.run") as run:
            source = Path(work)/"one"
            source.write_bytes(b"keep")
            for dest in [source, Path(work)/"two"]:
                with self.assertRaises(ValueError):
                    guest.execute(source, source, source, source, dest, "bytes")
            self.assertEqual(source.read_bytes(), b"keep")
            self.assertFalse(dest.exists())
            run.assert_not_called()

    def test_exact_utility_output(self):
        data = b"Mixed AbC\r\nsem newline final"
        for name, result in {
            "bytes": str(len(data)).encode() + b"\n", "lines": b"1\n",
            "lowercase": data.lower(), "uppercase": data.upper(),
            "sha256": hashlib.sha256(data).hexdigest().encode() + b"  -\n",
        }.items():
            self.assertEqual(guest.prepare(data, name), (data, result, b""))
        self.assertEqual(guest.prepare(b"", "lines"), (b"", b"0\n", b""))

    def test_windows_and_unix_line_endings_round_trip(self):
        mixed = "Olá\r\nÁgua\n終"
        unix = "Olá\nÁgua\n終".encode()
        windows = "Olá\r\nÁgua\r\n終".encode()
        for source in (mixed.encode(), codecs.BOM_UTF8 + mixed.encode(),
                       codecs.BOM_UTF16_BE + mixed.encode("utf-16-be"),
                       codecs.BOM_UTF16_LE + mixed.encode("utf-16-le")):
            self.assertEqual(guest.prepare(source, "unix-text"), (mixed.encode(), unix, b""))
            self.assertEqual(guest.prepare(source, "windows-text"),
                             (mixed.encode(), windows, codecs.BOM_UTF8))
        self.assertEqual(guest.prepare(codecs.BOM_UTF8 + windows, "unix-text")[1], unix)
        self.assertEqual(guest.prepare(b"", "windows-text"), (b"", b"", codecs.BOM_UTF8))

    def test_lossy_or_oversized_conversions_fail_early(self):
        for value in (b"\xff", b"\xff\xfeX", b"\0", b"one\rtwo",
                      codecs.BOM_UTF32_LE, codecs.BOM_UTF8 * 2, b"x" * (guest.LIMIT+1)):
            for mode in ("unix-text", "windows-text"):
                with self.assertRaises(ValueError):
                    guest.prepare(value, mode)
        with self.assertRaises(ValueError):
            guest.prepare(b"\n" * 12288, "windows-text")
        with self.assertRaises(ValueError):
            guest.prepare("漢".encode("utf-16") + "漢".encode("utf-16-le") * 9000, "unix-text")
        with self.assertRaises(ValueError):
            guest.prepare(b"data", "shell")
