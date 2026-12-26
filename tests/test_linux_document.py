import gzip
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
