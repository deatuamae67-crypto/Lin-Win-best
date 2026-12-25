"""Inventory committed Git submodule pins without fetching external code."""
import json
import subprocess
import sys

def git(*args):
    return subprocess.check_output(["git", *args])

def inventory():
    entries = []
    for record in git("ls-tree", "-rz", "HEAD").split(b"\0"):
        if not record:
            continue
        meta, path = record.split(b"\t", 1)
        mode, kind, oid = meta.decode("ascii").split()
        if mode == "160000":
            entries.append({"path": path.decode("utf-8"), "commit": oid})
    return {"schema": 1, "source_commit": git("rev-parse", "HEAD").decode().strip(),
            "scope": "direct committed Git submodule pins; not a complete SBOM",
            "dependencies": sorted(entries, key=lambda x: x["path"])}

if __name__ == "__main__":
    json.dump(inventory(), sys.stdout, indent=2)
    print()
