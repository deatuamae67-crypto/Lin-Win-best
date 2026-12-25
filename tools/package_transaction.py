"""Recoverable staging transactions. Exclusive trusted host directories only."""
import json
import os
from pathlib import Path
from tools.driver_package_integrity import verify
from tools.install_backup import backup_existing, copy_atomic, restore
from tools.staged_install import digest
from tools.install_journal import prepare, transition, pending

def safe_name(name):
    if not isinstance(name,str) or not name or name in (".","..") or any(c in name for c in "/\\:<>|?*") or '"' in name or name.endswith((".", " ")) or any(ord(c)<32 for c in name):
        raise ValueError("only simple filenames supported")
    import re
    if re.fullmatch(r"(?i)(CON|PRN|AUX|NUL|COM[1-9¹²³]|LPT[1-9¹²³])",name.split(".")[0].rstrip()):
        raise ValueError("reserved name")

def regular(path):
    if path.is_symlink() or (path.exists() and not path.is_file()):
        raise ValueError("not a regular file")

def apply(database, source, target, backups, manifest, removals=()):
    source,target,backups=[Path(x).resolve(strict=True) for x in (source,target,backups)]
    roots=(source,target,backups)
    if any(a==b or a in b.parents or b in a.parents for i,a in enumerate(roots) for b in roots[i+1:]):
        raise ValueError("overlapping roots")
    verify(source,manifest)
    names=list(manifest)+list(removals)
    for name in names:
        safe_name(name)
    if len(set(n.casefold() for n in names))!=len(names):
        raise ValueError("duplicate target")
    op=prepare(database,str(target))
    folder=backups/op
    try:
        folder.mkdir()
        entries=[]
        for i,name in enumerate(sorted(names)):
            dest=target/name
            regular(dest)
            old=digest(dest) if dest.exists() else None
            if old is not None:
                backup_existing(dest,folder/str(i))
                if digest(folder/str(i))!=old:
                    raise ValueError("backup mismatch")
            entries.append([name,old,str(i)])
        with (folder/"plan.json").open("x",encoding="utf-8") as f:
            json.dump(entries,f)
            f.flush()
            os.fsync(f.fileno())
    except Exception:
        transition(database,op,"prepared","aborted")
        raise
    transition(database,op,"prepared","applying")
    for name in sorted(names):
        dest=target/name
        if name in manifest:
            copy_atomic(source/name,dest)
        else:
            dest.unlink(missing_ok=True)
    transition(database,op,"applying","verifying")
    for name in names:
        dest=target/name
        if name in manifest:
            if digest(dest)!=manifest[name]:
                raise ValueError("replacement mismatch")
        elif dest.exists():
            raise ValueError("removal failed")
    transition(database,op,"verifying","committed")
    return op

def recover(database, backups):
    backups=Path(backups).resolve(strict=True)
    for op,target,state in pending(database):
        if state=="prepared":
            transition(database,op,state,"aborted")
            continue
        folder=backups/op
        entries=json.loads((folder/"plan.json").read_text(encoding="utf-8"))
        for i,(name,old,slot) in enumerate(entries):
            safe_name(name)
            if slot!=str(i):
                raise ValueError("invalid backup slot")
            regular(Path(target)/name)
            if old is not None and digest(folder/slot)!=old:
                raise ValueError("backup mismatch")
        if state!="recovery_required":
            transition(database,op,state,"recovery_required")
        for name,old,slot in reversed(entries):
            dest=Path(target)/name
            if old is None:
                dest.unlink(missing_ok=True)
            else:
                restore(folder/slot,dest)
                if digest(dest)!=old:
                    raise ValueError("restore mismatch")
        transition(database,op,"recovery_required","rolled_back")
