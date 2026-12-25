"""Verify every recorded gitlink and the checked-out build inputs."""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).rstrip()


def verify(only=None):
    lock = json.loads((ROOT / "upstream/sources.lock.json").read_text(encoding="utf-8"))
    sources = {}
    for source in lock["sources"]:
        name = source["name"].lower()
        path = "upstream/" + name
        if name in sources or source.get("path", path) != path:
            raise SystemExit(f"Duplicate or mismatched source path: {path}")
        sources[name] = (path, source["commit"])
    if only is not None and only not in sources:
        raise SystemExit(f"Unknown upstream: {only}")
    entries = git("ls-tree", "HEAD:upstream").splitlines()
    actual = {line.split("\t", 1)[1]: line.split()[2] for line in entries
              if line.startswith("160000 commit ")}
    if set(actual) != set(sources):
        raise SystemExit(f"Unmatched gitlinks: {sorted(set(actual) ^ set(sources))}")
    for name, (path, expected) in sources.items():
        if actual[name] != expected:
            raise SystemExit(f"Gitlink mismatch: {path}")
        if only is not None and name != only:
            continue
        if not (ROOT / path / ".git").exists():
            raise SystemExit(f"Missing checkout: {path}")
        if git("-C", path, "rev-parse", "HEAD") != expected:
            raise SystemExit(f"Checkout mismatch: {path}")
        if git("-C", path, "status", "--porcelain", "--ignore-submodules=none"):
            raise SystemExit(f"Dirty checkout: {path}")
        print(f"Verified {path}: {expected}")
    paths = ["--", sources[only][0]] if only is not None else []
    for line in git("submodule", "status", "--recursive", *paths).splitlines():
        if not line.startswith(" "):
            raise SystemExit(f"Nested submodule mismatch: {line}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only", help="Limit checkout checks to one build input. Always verify all gitlinks.")
    verify(parser.parse_args().only)
