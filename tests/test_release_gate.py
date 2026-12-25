import unittest,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"tools"))
from release_gate import validate,REQUIRED
class Gate(unittest.TestCase):
 def test_missing(self):self.assertFalse(validate({}))
 def test_image_binding(self):
    h="a"*64
    d={"architecture":"x86","image_sha256":h,"checks":{k:{"passed":True,"evidence":"fixture","image_sha256":h} for k in REQUIRED}}
    self.assertTrue(validate(d))
    d["checks"]["isolation"]["image_sha256"]="b"*64
    self.assertFalse(validate(d))
    d["checks"]["isolation"]["image_sha256"]=h
    d["checks"]["boot_to_desktop"]["passed"]=False
    self.assertFalse(validate(d))
