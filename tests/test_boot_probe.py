import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch, MagicMock

from tools import boot_probe

class BootProbeTests(unittest.TestCase):
    def probe(self, output):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            iso = root / "test.iso"
            iso.write_bytes(b"test image")
            log = root / "serial.log"
            log.write_bytes(b"READY")  # stale output must not count
            proc = MagicMock()
            proc.poll.return_value = 1
            def launch(*args, **kwargs):
                self.assertEqual(log.read_bytes(), b"")
                log.write_bytes(output)
                return proc
            proc.__enter__.return_value = proc
            argv = ["boot_probe", str(iso), "--marker", "READY",
                    "--log", str(log), "--timeout", "1"]
            with patch.object(sys, "argv", argv), patch.object(
                    subprocess, "Popen", side_effect=launch):
                return boot_probe.main()

    def test_guest_marker(self):
        self.assertEqual(self.probe(b"READY"), 0)

    def test_missing_marker(self):
        self.assertEqual(self.probe(b"boot failed"), 1)

    def test_stale_marker(self):
        self.assertEqual(self.probe(b""), 1)

if __name__ == "__main__":
    unittest.main()
