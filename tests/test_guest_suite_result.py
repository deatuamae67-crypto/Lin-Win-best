import unittest
from tools.guest_suite_result import EXPECTED,validate
class GuestSuiteTests(unittest.TestCase):
    def test_complete(self):
        text="\n".join("TEST="+x for x in sorted(EXPECTED))+"\nLINWIN_SUITE_FAILURES=0\nLINWIN_SUITE_PASS\n"
        validate(text)
        for bad in (text.replace("TEST=filesystem\n",""),text.replace("FAILURES=0","FAILURES=1"),text+"TEST=filesystem\n"):
            with self.assertRaises(ValueError): validate(bad)
