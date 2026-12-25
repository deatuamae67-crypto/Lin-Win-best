import hashlib
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from tools.staged_install import install, recover_pending
from tools.install_journal import pending, prepare, record_backup, transition

class StagedTests(unittest.TestCase):
    def test_install_and_recovery(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            target,update,db=root/"target",root/"update",root/"journal"
            target.write_bytes(b"old")
            update.write_bytes(b"new")
            expected=hashlib.sha256(b"new").hexdigest()
            def corrupt(source,dest):
                dest.write_bytes(b"bad")
            with patch("tools.staged_install.copy_atomic",side_effect=corrupt):
                with self.assertRaises(ValueError):
                    install(db,target,update,root,expected)
            self.assertEqual(target.read_bytes(),b"old")
            self.assertEqual(pending(db),[])
            op=install(db,target,update,root,expected)
            self.assertEqual(target.read_bytes(),b"new")
            self.assertEqual((root/(op+".bak")).read_bytes(),b"old")
            self.assertEqual(pending(db),[])

    def test_restart_recovery(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            target,backup,db=root/"target",root/"backup",root/"journal"
            target.write_bytes(b"partial")
            backup.write_bytes(b"old")
            op=prepare(db,str(target))
            record_backup(db,op,str(backup),hashlib.sha256(b"old").hexdigest())
            transition(db,op,"prepared","applying")
            recover_pending(db)
            self.assertEqual(target.read_bytes(),b"old")
            self.assertEqual(pending(db),[])
            recover_pending(db)
