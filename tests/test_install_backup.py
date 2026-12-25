import tempfile
import unittest
from pathlib import Path
from tools.install_backup import backup_existing, copy_atomic, restore

class BackupTests(unittest.TestCase):
    def test_restore(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            target, backup, update = [root/n for n in ("target","backup","update")]
            target.write_bytes(b"old")
            update.write_bytes(b"new")
            backup_existing(target,backup)
            with self.assertRaises(FileExistsError):
                backup_existing(target,backup)
            copy_atomic(update,target)
            self.assertEqual(target.read_bytes(),b"new")
            restore(backup,target)
            self.assertEqual(target.read_bytes(),b"old")
            self.assertEqual(backup.read_bytes(),b"old")
    def test_same_file(self):
        with tempfile.TemporaryDirectory() as d:
            f=Path(d)/"file"
            f.write_bytes(b"data")
            with self.assertRaises(ValueError):
                copy_atomic(f,f)
