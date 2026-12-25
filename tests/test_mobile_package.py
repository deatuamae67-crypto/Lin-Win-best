import unittest,tempfile,zipfile,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"tools"))
from inspect_mobile_package import inspect
class Mobile(unittest.TestCase):
    def check(self,names):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"sample.zip"
            with zipfile.ZipFile(p,"w") as z:
                for n in names:z.writestr(n,b"fixture")
            return inspect(p)
    def test_apk(self):
        r=self.check(["AndroidManifest.xml","lib/arm64-v8a/test.so"])
        self.assertEqual(r["kind"],"APK candidate")
        self.assertEqual(r["android_native_abis"],["arm64-v8a"])
        self.assertFalse(r["execution_authorized"])
    def test_ipa(self):
        self.assertEqual(self.check(["Payload/Test.app/Info.plist"])["kind"],"IPA candidate")
    def test_ambiguous(self):
        self.assertEqual(self.check(["AndroidManifest.xml","Payload/Test.app/Info.plist"])["kind"],"ambiguous")
    def test_traversal(self):
        with self.assertRaises(ValueError):self.check(["../escape"])
