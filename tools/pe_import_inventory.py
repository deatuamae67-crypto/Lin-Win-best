"""Inventory direct PE DLL dependencies using GNU objdump; no execution."""
import argparse
import json
import re
import subprocess
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("binary",type=Path)
p.add_argument("--objdump",default="objdump")
a=p.parse_args()
r=subprocess.run([a.objdump,"-p",str(a.binary.resolve())],capture_output=True,text=True,check=True,timeout=60)
dlls=sorted(set(x.lower() for x in re.findall(r"^\s*DLL Name:\s*(\S+)\s*$",r.stdout,re.M)))
print(json.dumps({"binary":a.binary.name,"direct_import_dlls":dlls},indent=2))
