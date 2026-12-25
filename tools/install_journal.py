"""Persistent host-side installation state machine; no external side effects."""
import sqlite3
from contextlib import closing, contextmanager
from uuid import uuid4

TRANSITIONS = {
    "prepared": {"applying", "aborted"},
    "applying": {"verifying", "recovery_required"},
    "verifying": {"committed", "recovery_required"},
    "recovery_required": {"rolled_back"},
}

@contextmanager
def transaction(database):
    with closing(sqlite3.connect(database, timeout=10, isolation_level=None)) as db:
        db.execute("PRAGMA synchronous=FULL")
        db.execute("BEGIN IMMEDIATE")
        try:
            db.execute("CREATE TABLE IF NOT EXISTS operations (id TEXT PRIMARY KEY, target TEXT NOT NULL, state TEXT NOT NULL)")
            db.execute("CREATE UNIQUE INDEX IF NOT EXISTS active_target ON operations(target) WHERE state NOT IN ('committed','aborted','rolled_back')")
            db.execute("CREATE TABLE IF NOT EXISTS events (seq INTEGER PRIMARY KEY, operation TEXT NOT NULL, state TEXT NOT NULL)")
            db.execute("CREATE TABLE IF NOT EXISTS recovery (operation TEXT PRIMARY KEY, backup TEXT NOT NULL, original_hash TEXT NOT NULL)")
            yield db
            db.execute("COMMIT")
        except BaseException:
            if db.in_transaction:
                db.execute("ROLLBACK")
            raise

def prepare(database, target):
    if not isinstance(target, str) or not target.strip():
        raise ValueError("invalid target")
    operation = uuid4().hex
    with transaction(database) as db:
        db.execute("INSERT INTO operations VALUES (?, ?, 'prepared')", (operation, target))
        db.execute("INSERT INTO events(operation,state) VALUES (?, 'prepared')", (operation,))
    return operation

def transition(database, operation, expected, next_state):
    if next_state not in TRANSITIONS.get(expected, set()):
        raise ValueError("invalid transition")
    with transaction(database) as db:
        cursor = db.execute("UPDATE operations SET state=? WHERE id=? AND state=?", (next_state, operation, expected))
        if cursor.rowcount != 1:
            raise ValueError("operation missing or state changed")
        db.execute("INSERT INTO events(operation,state) VALUES (?,?)", (operation,next_state))

def pending(database):
    with transaction(database) as db:
        return db.execute("SELECT id,target,state FROM operations WHERE state NOT IN ('committed','aborted','rolled_back') ORDER BY id").fetchall()

def record_backup(database, operation, backup, original_hash):
    with transaction(database) as db:
        if db.execute("SELECT state FROM operations WHERE id=?", (operation,)).fetchone() != ("prepared",):
            raise ValueError("operation not prepared")
        db.execute("INSERT INTO recovery VALUES (?,?,?)", (operation, backup, original_hash))

def recovery_record(database, operation):
    with transaction(database) as db:
        return db.execute("SELECT backup,original_hash FROM recovery WHERE operation=?", (operation,)).fetchone()
