import hashlib
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from tools.staged_package import replace_package
from tools.install_backup import copy_atomic

class PackageTests(unittest.TestCase):
    def test_partial_failure(self):
        with tempfile.TemporaryDirectory() as d:
            source,target,backup=[Path(d)/n for n in ("source","target","backup")]
            for root in (source,target,backup):
                root.mkdir()
            manifest={}
            for name in ("a.sys","b.sys"):
                (source/name).write_bytes(b"new")
                (target/name).write_bytes(b"old")
                manifest[name]=hashlib.sha256(b"new").hexdigest()
            def fail_second(src,dst):
                copy_atomic(src,dst)
                if dst.name=="b.sys":
                    raise OSError("simulated failure")
            with patch("tools.staged_package.copy_atomic",side_effect=fail_second):
                with self.assertRaises(OSError):
                    replace_package(source,target,backup,manifest)
            for name in manifest:
                self.assertEqual((target/name).read_bytes(),b"old")
