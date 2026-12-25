"""Single-file backup and atomic replacement for trusted host staging directories."""
import os
import shutil
import tempfile
from pathlib import Path

def copy_atomic(source, destination):
    source, destination = Path(source), Path(destination)
    if source.is_symlink() or not source.is_file() or destination.is_symlink():
        raise ValueError("regular files required")
    if destination.exists() and not destination.is_file():
        raise ValueError("destination is not a regular file")
    if source.resolve() == destination.resolve():
        raise ValueError("source and destination coincide")
    fd, temporary = tempfile.mkstemp(prefix=".linwin-", dir=destination.parent)
    try:
        with os.fdopen(fd, "wb") as output, source.open("rb") as input_file:
            shutil.copyfileobj(input_file, output, 1024*1024)
            output.flush()
            os.fsync(output.fileno())
        os.replace(temporary, destination)
    finally:
        if os.path.exists(temporary):
            os.unlink(temporary)

def backup_existing(source, backup):
    source, backup = Path(source), Path(backup)
    if source.is_symlink() or not source.is_file():
        raise ValueError("existing regular source required")
    with source.open("rb") as input_file:
        with backup.open("xb") as output:
            shutil.copyfileobj(input_file, output, 1024*1024)
            output.flush()
            os.fsync(output.fileno())

def restore(backup, destination):
    copy_atomic(backup, destination)
