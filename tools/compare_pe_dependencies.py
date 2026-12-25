"""Compare direct import DLL names with a supplied extracted NT filesystem."""
import argparse,json
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("imports",type=Path)
p.add_argument("system_root",type=Path)
a=p.parse_args()
required=json.loads(a.imports.read_text())["direct_import_dlls"]
if not a.system_root.is_dir(): p.error("missing extracted filesystem")
available={f.name.casefold() for f in a.system_root.rglob("*") if f.is_file() and f.suffix.casefold()==".dll"}
missing=sorted(set(x.casefold() for x in required)-available)
print(json.dumps({"present_by_name":sorted(set(required)-set(missing)),"missing_by_name":missing,"scope":"filename inventory only; exports and loader behavior unverified"},indent=2))
raise SystemExit(bool(missing))
