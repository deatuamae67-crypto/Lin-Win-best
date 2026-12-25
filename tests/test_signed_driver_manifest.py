import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.exceptions import InvalidSignature
from tools.verify_signed_driver_manifest import verify_signed

class SignedTests(unittest.TestCase):
    def test_signature_and_content(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            f = root / "driver.sys"
            f.write_bytes(b"sample")
            manifest = json.dumps({f.name: hashlib.sha256(b"sample").hexdigest()}).encode()
            key = Ed25519PrivateKey.generate()
            public = key.public_key().public_bytes_raw()
            sig = key.sign(manifest)
            verify_signed(root, manifest, sig, public)
            with self.assertRaises(InvalidSignature):
                verify_signed(root, manifest+b" ", sig, public)
            with self.assertRaises(InvalidSignature):
                verify_signed(root, manifest, sig, Ed25519PrivateKey.generate().public_key().public_bytes_raw())
            f.write_bytes(b"tampered")
            with self.assertRaises(ValueError):
                verify_signed(root, manifest, sig, public)
