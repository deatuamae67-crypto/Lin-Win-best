import hashlib
import tempfile
import unittest
from pathlib import Path
from tools.driver_package_integrity import verify

class IntegrityTests(unittest.TestCase):
    def test_inventory(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            f = root / "driver.sys"
            f.write_bytes(b"sample")
            manifest = {f.name: hashlib.sha256(b"sample").hexdigest()}
            verify(root, manifest)
            f.write_bytes(b"changed")
            with self.assertRaises(ValueError):
                verify(root, manifest)
            f.write_bytes(b"sample")
            (root / "extra.inf").touch()
            with self.assertRaises(ValueError):
                verify(root, manifest)
            (root / "extra.inf").unlink()
            f.unlink()
            with self.assertRaises(ValueError):
                verify(root, manifest)
    def test_unsafe(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("../driver.sys", "C:/driver.sys", "/driver.sys"):
                with self.assertRaises(ValueError):
                    verify(d, {name: "0"*64})

if __name__ == "__main__":
    unittest.main()
