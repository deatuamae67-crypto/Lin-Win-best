import sqlite3
import tempfile
import unittest
from pathlib import Path
from tools.install_journal import prepare, transition, pending

class JournalTests(unittest.TestCase):
    def test_recovery(self):
        with tempfile.TemporaryDirectory() as d:
            db = Path(d)/"journal.db"
            op = prepare(db,"driver:a")
            with self.assertRaises(sqlite3.IntegrityError):
                prepare(db,"driver:a")
            with self.assertRaises(ValueError):
                transition(db,op,"prepared","committed")
            transition(db,op,"prepared","applying")
            self.assertEqual(pending(db),[(op,"driver:a","applying")])
            transition(db,op,"applying","recovery_required")
            transition(db,op,"recovery_required","rolled_back")
            self.assertEqual(pending(db),[])
            prepare(db,"driver:a")
    def test_commit(self):
        with tempfile.TemporaryDirectory() as d:
            db = Path(d)/"journal.db"
            op = prepare(db,"app:b")
            transition(db,op,"prepared","applying")
            transition(db,op,"applying","verifying")
            with self.assertRaises(ValueError):
                transition(db,op,"applying","verifying")
            transition(db,op,"verifying","committed")
            self.assertEqual(pending(db),[])
