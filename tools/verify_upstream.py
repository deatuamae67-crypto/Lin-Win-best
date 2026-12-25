import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()

def main():
    lock = json.loads((ROOT / "upstream/sources.lock.json").read_text())
    for source in lock["sources"]:
        path = "upstream/" + source["name"].lower()
        expected = source["commit"]
        entry = git("ls-tree", "HEAD", "--", path).split()
        if entry[:3] != ["160000", "commit", expected]:
            raise SystemExit(f"Gitlink mismatch: {path}")
        actual = git("-C", path, "rev-parse", "HEAD")
        if actual != expected:
            raise SystemExit(f"Checkout mismatch: {path}: {actual}")
        if git("-C", path, "status", "--porcelain"):
            raise SystemExit(f"Dirty checkout: {path}")
        print(f"Verified {path}: {actual}")
    for line in git("submodule", "status", "--recursive").splitlines():
        if line.startswith(("-", "+", "U")):
            raise SystemExit(f"Nested submodule mismatch: {line}")

if __name__ == "__main__":
    main()
