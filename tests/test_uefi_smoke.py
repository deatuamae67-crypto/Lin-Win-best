"""Negative controls use real short-lived pipes without requiring QEMU."""
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from tools import uefi_smoke as smoke


class MonitorTests(unittest.TestCase):
    def play(self, output, timeout=1):
        previous = io.BytesIO(b"INFO executive monitor ready; press ? for commands\n")
        with subprocess.Popen([sys.executable, "-c", output], stdout=subprocess.PIPE,
                              stdin=subprocess.PIPE, bufsize=0) as vm:
            try:
                return smoke.interact(vm, previous, False, timeout)
            finally:
                if vm.poll() is None:
                    vm.kill()
                vm.wait()

    def test_existing_log_is_not_evidence(self):
        with self.assertRaises(EOFError):
            self.play("pass")

    def test_silence_fails(self):
        with self.assertRaises(TimeoutError):
            self.play("import time; time.sleep(10)", 0.1)

    def test_panic_or_reordered_marker_fails(self):
        for line in ("PANIC", "INFO IPC initialized", "ERROR memory map"):
            with self.subTest(line=line), self.assertRaises(RuntimeError):
                self.play(f"print({line!r})")

    def test_missing_memory_and_unexpected_video(self):
        for line, index, headless in [(b"Managed pages: 0", 1, False),
                                       (b"GOP: 1x1 stride=1", -1, True),
                                       (b"GOP: 1280x800 stride=1", -1, False),
                                       (b"GOP: 0x0 stride=0", -1, False)]:
            with self.assertRaises(RuntimeError):
                smoke.check_line(line, smoke.DIALOG[index][1], headless)

    def test_persistent_frame_round_trip(self):
        replies = {"m": "Managed pages: 4097", "b": "Allocated frame: 1048576 free=4096",
                   "f": "Released frame: 1048576 free=4097"}
        smoke.check_frames(replies)
        for key, bad in [("m", "Managed pages: 100"),
                         ("b", "Allocated frame: 1048576 free=4097"),
                         ("f", "Released frame: 1048576 free=4096"),
                         ("f", "Released frame: 1052672 free=4097")]:
            with self.assertRaises(RuntimeError):
                smoke.check_frames({**replies, key: bad})
        for address in [0, 4096, 1048577]:
            with self.assertRaises(RuntimeError):
                smoke.check_frames({**replies, "b": f"Allocated frame: {address} free=4096",
                                    "f": f"Released frame: {address} free=4097"})

    def test_heap_must_be_whole_after_boot_log_read(self):
        pattern = dict(smoke.DIALOG)[b"h"]
        for line in (b"Heap: blocks=1 free=16128 largest=16128",
                     b"Heap: blocks=0 free=16384 largest=4096",
                     b"Heap: blocks=0 free=16383 largest=16383"):
            with self.assertRaises(RuntimeError):
                smoke.check_line(line, pattern, False)

    def test_disk_must_be_new(self):
        with tempfile.TemporaryDirectory() as root:
            disk = Path(root) / "existing"
            disk.write_bytes(b"keep")
            with self.assertRaises(ValueError):
                smoke.make_disk(disk, disk)
            self.assertEqual(disk.read_bytes(), b"keep")

    def test_other_pe_subsystems_rejected(self):
        data = bytearray(160)
        data[:2] = b"MZ"
        data[60] = 64
        data[64:70] = b"PE\0\0\x64\x86"
        data[88:90] = b"\x0b\x02"
        data[156] = 3
        with self.assertRaises(ValueError):
            smoke.validate_efi(data)
        data[156] = 10
        smoke.validate_efi(data)
