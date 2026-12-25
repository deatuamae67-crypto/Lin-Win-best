import tempfile
import unittest
from pathlib import Path
from tools.driver_policy_state import advance_floor, read_floors

class StateTests(unittest.TestCase):
    def test_persistence(self):
        with tempfile.TemporaryDirectory() as d:
            db = Path(d)/"policy.db"
            advance_floor(db,"a",5)
            advance_floor(db,"b",2)
            with self.assertRaises(ValueError):
                advance_floor(db,"a",4)
            self.assertEqual(read_floors(db),{"a":5,"b":2})
            advance_floor(db,"a",6)
            self.assertEqual(read_floors(db),{"a":6,"b":2})
    def test_invalid(self):
        with tempfile.TemporaryDirectory() as d:
            for value in (-1, True, 2**63):
                with self.assertRaises(ValueError):
                    advance_floor(Path(d)/"policy.db","a",value)
