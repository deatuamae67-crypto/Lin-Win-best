import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from tools.driver_release_policy import verify_release

class ReleasePolicyTests(unittest.TestCase):
    def test_policy(self):
        with tempfile.TemporaryDirectory() as d:
            Path(d, "driver.sys").write_bytes(b"test")
            key = Ed25519PrivateKey.generate()
            keys = {"active": key.public_key().public_bytes_raw()}
            payload = json.dumps({"package":"example","sequence":5,"files":{"driver.sys":hashlib.sha256(b"test").hexdigest()}}).encode()
            sig = key.sign(payload)
            self.assertEqual(verify_release(d,payload,sig,"active",keys,{"example":5}),("example",5))
            for kid, trust, floors in [("active",keys,{"example":6}),("revoked",keys,{"example":5}),("active",{},{"example":5}),("active",keys,{})]:
                with self.assertRaises(ValueError):
                    verify_release(d,payload,sig,kid,trust,floors)
