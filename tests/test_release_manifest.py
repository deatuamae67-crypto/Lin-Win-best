import unittest,tempfile
from pathlib import Path
from tools.release_manifest import inventory
class InventoryTest(unittest.TestCase):
    def test_change(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"image.iso"
            p.write_bytes(b"abc")
            before=inventory(Path(d))
            p.write_bytes(b"abd")
            self.assertNotEqual(before,inventory(Path(d)))
    def test_empty(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(ValueError): inventory(Path(d))
