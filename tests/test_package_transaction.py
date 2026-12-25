import hashlib
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from tools.package_transaction import apply,recover
from tools.package_plan import plan
from tools.install_backup import copy_atomic

class PackageTransactionTests(unittest.TestCase):
    def test_dependencies(self):
        self.assertEqual(plan(["a"],{"a":["b"],"b":[]}),["b","a"])
        for graph in ({"a":["b"]},{"a":["a"]}):
            with self.assertRaises(ValueError):
                plan(["a"],graph)
    def test_recovery(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            s,t,b=[root/n for n in ("source","target","backup")]
            for x in (s,t,b): x.mkdir()
            (t/"a").write_bytes(b"old")
            (t/"z").write_bytes(b"remove")
            manifest={}
            for n in ("a","b"):
                (s/n).write_bytes(b"new")
                manifest[n]=hashlib.sha256(b"new").hexdigest()
            def fail(src,dst):
                copy_atomic(src,dst)
                if dst.name=="b": raise OSError("interruption")
            with patch("tools.package_transaction.copy_atomic",side_effect=fail):
                with self.assertRaises(OSError):
                    apply(root/"db",s,t,b,manifest,["z"])
            recover(root/"db",b)
            self.assertEqual((t/"a").read_bytes(),b"old")
            self.assertFalse((t/"b").exists())
            self.assertEqual((t/"z").read_bytes(),b"remove")
            apply(root/"db",s,t,b,manifest,["z"])
            self.assertFalse((t/"z").exists())
            self.assertEqual((t/"b").read_bytes(),b"new")
