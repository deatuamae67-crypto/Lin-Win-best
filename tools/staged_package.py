"""Multi-file staging replacement with verified backups and conservative rollback."""
from pathlib import Path
from tools.driver_package_integrity import verify
from tools.install_backup import backup_existing, copy_atomic, restore
from tools.staged_install import digest

def replace_package(source, target, backup, manifest):
    source, target, backup = [Path(x).resolve(strict=True) for x in (source,target,backup)]
    roots=(source,target,backup)
    if any(a==b or a in b.parents or b in a.parents for i,a in enumerate(roots) for b in roots[i+1:]):
        raise ValueError("staging roots must be disjoint")
    verify(source,manifest)
    if any(backup.iterdir()):
        raise ValueError("backup directory must be empty")
    originals={}
    for name in sorted(manifest):
        dest=target/name
        if not dest.is_file() or dest.is_symlink() or any(parent.is_symlink() for parent in dest.parents if parent!=target):
            raise ValueError("existing regular target required")
        saved=backup/name
        saved.parent.mkdir(parents=True,exist_ok=True)
        originals[name]=digest(dest)
        backup_existing(dest,saved)
        if digest(saved)!=originals[name]:
            raise ValueError("backup mismatch")
    attempted=[]
    try:
        for name in sorted(manifest):
            attempted.append(name)
            copy_atomic(source/name,target/name)
            if digest(target/name)!=manifest[name]:
                raise ValueError("replacement mismatch")
    except Exception:
        for name in reversed(attempted):
            if digest(backup/name)!=originals[name]:
                raise ValueError("backup mismatch; manual recovery required")
            restore(backup/name,target/name)
            if digest(target/name)!=originals[name]:
                raise ValueError("restore mismatch; manual recovery required")
        raise
    return originals
