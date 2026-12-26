import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import desktop_recovery as recovery


class RecoveryTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.source = self.root / "source.qcow2"
        self.source.write_bytes(b"fixture")
        self.backup = self.root / "backup"
        self.output = self.root / "recovered"
        self.info = {"format": "qcow2", "virtual-size": recovery.SIZE,
                     "format-specific": {"data": {}}}

    def test_reject_unsafe_metadata(self):
        recovery.validate_metadata(self.info)
        for key, bad in (("format", "raw"), ("backing-filename", "another.qcow2"),
                         ("encrypted", True), ("dirty-flag", True),
                         ("snapshots", [{"name": "old"}]), ("virtual-size", 1)):
            with self.subTest(key=key), self.assertRaises(ValueError):
                recovery.validate_metadata({**self.info, key: bad})
        for key in ("data-file", "corrupt", "encrypt"):
            with self.assertRaises(ValueError):
                recovery.validate_metadata({**self.info, "format-specific": {"data": {key: True}}})

    def test_recovered_disk_is_independent(self):
        with patch.object(recovery, "run", return_value=json.dumps(self.info)):
            before = recovery.copy_disk(self.source, self.backup)
            self.assertEqual(recovery.verify(self.backup), before["sha256"])
            recovery.copy_disk(self.backup, self.output, restore=True)
            self.assertEqual((self.output / recovery.DISK).read_bytes(), b"fixture")
            self.assertTrue((self.output / "start-desktop.cmd").is_file())
            self.assertFalse((self.backup / "start-desktop.sh").exists())
            (self.output / recovery.DISK).write_bytes(b"new")
            self.assertEqual(recovery.verify(self.backup), before["sha256"])
            self.assertEqual(self.source.read_bytes(), b"fixture")
            with self.assertRaises(FileExistsError):
                recovery.copy_disk(self.source, self.output)

    def test_reject_changed_copy_before_reopening(self):
        with patch.object(recovery, "run", return_value=json.dumps(self.info)):
            recovery.copy_disk(self.source, self.backup)
        (self.backup / recovery.DISK).write_bytes(b"changed")
        with patch.object(recovery, "run") as run, self.assertRaises(ValueError):
            recovery.copy_disk(self.backup, self.output, restore=True)
        run.assert_not_called()
        self.assertFalse(self.output.exists())

    def test_concurrent_change_and_partial_publication(self):
        with patch.object(recovery, "check", side_effect=["a"*64, "b"*64]):
            with self.assertRaises(ValueError):
                recovery.copy_disk(self.source, self.backup)
        self.assertFalse(self.backup.exists())
        with (patch.object(recovery, "run", return_value=json.dumps(self.info)),
              patch.object(recovery.os, "link", side_effect=OSError("unsupported")),
              self.assertRaises(OSError)):
            recovery.copy_disk(self.source, self.backup)
        self.assertFalse(self.backup.exists())
        self.assertEqual(self.source.read_bytes(), b"fixture")

    def test_require_the_installed_desktop_before_update(self):
        def read(volume, name):
            if name == "freeldr.ini":
                return b"[FREELOADER]\r\nDefaultOS=ReactOS\r\n"
            return recovery.live.START
        with (patch.object(recovery.installed_media, "volume", return_value="fat"),
              patch.object(recovery.installed_media, "read_disk", side_effect=read) as load):
            self.assertEqual(recovery.desktop_volume("closed.raw"), "fat")
            load.side_effect = lambda v, name: b"not our startup"
            with self.assertRaises(ValueError):
                recovery.desktop_volume("closed.raw")
            load.side_effect = lambda v, name: recovery.live.START
            with self.assertRaises(ValueError):
                recovery.desktop_volume("closed.raw")

    def test_upgrade_does_not_replace_a_directory(self):
        self.output.mkdir()
        with patch.object(recovery, "check") as check, self.assertRaises(FileExistsError):
            recovery.upgrade(self.source, self.output)
        check.assert_not_called()
