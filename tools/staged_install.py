"""Single-file staging transaction; never use for active system files."""
import hashlib
from pathlib import Path
from tools.install_backup import backup_existing, copy_atomic, restore
from tools.install_journal import prepare, transition, pending, record_backup, recovery_record

def digest(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def install(database, target, update, backup_dir, expected_hash):
    target, update, backup_dir = map(Path, (target, update, backup_dir))
    if target.is_symlink() or update.is_symlink() or not target.is_file() or not update.is_file():
        raise ValueError("regular existing staging files required")
    if target.resolve() == update.resolve() or digest(update) != expected_hash:
        raise ValueError("invalid update")
    target = target.resolve()
    op = prepare(database, str(target))
    backup = backup_dir / (op + ".bak")
    try:
        original = digest(target)
        backup_existing(target, backup)
        if digest(backup) != original:
            raise ValueError("backup verification failed")
    except Exception:
        transition(database, op, "prepared", "aborted")
        raise
    record_backup(database, op, str(backup.resolve()), original)
    transition(database, op, "prepared", "applying")
    state = "applying"
    try:
        copy_atomic(update, target)
        transition(database, op, state, "verifying")
        state = "verifying"
        if digest(target) != expected_hash:
            raise ValueError("installed content mismatch")
    except Exception:
        transition(database, op, state, "recovery_required")
        if digest(backup) != original:
            raise ValueError("backup changed; manual recovery required")
        restore(backup, target)
        if digest(target) != original:
            raise ValueError("restore verification failed")
        transition(database, op, "recovery_required", "rolled_back")
        raise
    transition(database, op, "verifying", "committed")
    return op

def recover_pending(database):
    """Run only with exclusive ownership of the trusted staging environment."""
    for op, target, state in pending(database):
        if state == "prepared":
            transition(database, op, state, "aborted")
            continue
        record = recovery_record(database, op)
        if record is None:
            raise ValueError("missing recovery metadata: " + op)
        backup, original = record
        if digest(backup) != original:
            raise ValueError("invalid backup: " + op)
        if state != "recovery_required":
            transition(database, op, state, "recovery_required")
        restore(backup, target)
        if digest(target) != original:
            raise ValueError("restore verification failed: " + op)
        transition(database, op, "recovery_required", "rolled_back")
