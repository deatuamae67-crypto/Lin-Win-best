from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import desktop_document as bridge


class DesktopDocumentTests(unittest.TestCase):
    def test_one_document_only(self):
        for bad in ["../other.txt", "a/*.txt", "C:\\a.txt", "A:B.txt", "com1.txt",
                    "a.txt.exe", "name .txt", "NUL.txt", ".txt", "A?.txt"]:
            with self.assertRaises(ValueError):
                bridge.name(bad)
        self.assertEqual(bridge.name("Notas 2.txt"), bridge.DOCUMENTS + "Notas 2.txt")

    def test_existing_disk_and_colliding_names_fail_before_conversion(self):
        with tempfile.TemporaryDirectory() as work, patch("subprocess.check_output") as run:
            source = Path(work)/"base.qcow2"
            source.write_bytes(b"keep")
            for dest, result in [(source, "out.txt"), (source.parent/"out", "IN.txt")]:
                with self.assertRaises(ValueError):
                    bridge.process(source, dest, "in.txt", result, "bytes", None, None, None)
            self.assertEqual(source.read_bytes(), b"keep")
            run.assert_not_called()
