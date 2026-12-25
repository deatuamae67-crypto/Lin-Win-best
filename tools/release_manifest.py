"""Generate or verify a deterministic artifact inventory; not a signature."""
import argparse, hashlib, json
from pathlib import Path
def inventory(root):
    entries=[]
    for p in sorted(root.rglob("*")):
        if p.is_symlink(): raise ValueError("symlink not allowed")
        if not p.is_file(): continue
        with p.open("rb") as f: digest=hashlib.file_digest(f,"sha256").hexdigest()
        entries.append({"path":p.relative_to(root).as_posix(),"bytes":p.stat().st_size,"sha256":digest})
    if not entries: raise ValueError("empty artifact directory")
    return {"schema":1,"files":entries}
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("mode",choices=["create","verify"])
    p.add_argument("root",type=Path)
    p.add_argument("manifest",type=Path)
    a=p.parse_args()
    root=a.root.resolve()
    if a.manifest.resolve().is_relative_to(root): p.error("manifest must be outside artifact directory")
    actual=inventory(root)
    if a.mode=="create": a.manifest.write_text(json.dumps(actual,indent=2)+"\n")
    elif json.loads(a.manifest.read_text())!=actual: raise SystemExit("manifest mismatch")
