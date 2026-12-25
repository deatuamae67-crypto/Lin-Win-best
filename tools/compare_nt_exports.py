"""Offline export-name comparison for two extracted PE system trees."""
import argparse,json,re,subprocess
from pathlib import Path
def exports(path,tool):
    r=subprocess.run([tool,"-p",str(path.resolve())],capture_output=True,text=True,check=True,timeout=60)
    if "[Ordinal/Name Pointer] Table" not in r.stdout:
        return []
    block=r.stdout.split("[Ordinal/Name Pointer] Table",1)[1]
    names=[]
    for line in block.splitlines():
        m=re.match(r"^\s*\[\s*\d+\]\s+(\S+)\s*$",line)
        if m: names.append(m.group(1))
        elif names: break
    return sorted(set(names))
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("left",type=Path)
    p.add_argument("right",type=Path)
    p.add_argument("--objdump",default="objdump")
    a=p.parse_args()
    l,r=map(set,(exports(a.left,a.objdump),exports(a.right,a.objdump)))
    print(json.dumps({"common":sorted(l&r),"left_only":sorted(l-r),"right_only":sorted(r-l),"scope":"named exports only; semantics unverified"},indent=2))
