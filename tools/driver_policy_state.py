"""Transactional host-side version floor storage in a trusted directory."""
import sqlite3
from contextlib import closing

def advance_floor(database, package, sequence):
    if not isinstance(package, str) or not package or type(sequence) is not int or not 0 <= sequence < 2**63:
        raise ValueError("invalid package or sequence")
    with closing(sqlite3.connect(database, timeout=10, isolation_level=None)) as db:
        db.execute("PRAGMA synchronous=FULL")
        db.execute("BEGIN IMMEDIATE")
        try:
            db.execute("CREATE TABLE IF NOT EXISTS floors (package TEXT PRIMARY KEY, sequence INTEGER NOT NULL CHECK(sequence >= 0))")
            row = db.execute("SELECT sequence FROM floors WHERE package=?", (package,)).fetchone()
            if row is not None and sequence < row[0]:
                raise ValueError("downgrade rejected")
            db.execute("INSERT INTO floors VALUES (?, ?) ON CONFLICT(package) DO UPDATE SET sequence=excluded.sequence", (package, sequence))
            db.execute("COMMIT")
        except BaseException:
            if db.in_transaction:
                db.execute("ROLLBACK")
            raise

def read_floors(database):
    with closing(sqlite3.connect(database, timeout=10)) as db:
        return dict(db.execute("SELECT package, sequence FROM floors"))
