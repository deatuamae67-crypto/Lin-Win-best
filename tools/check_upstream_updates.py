"""Report upstream revision drift, without changing any source pins."""
import json
from pathlib import Path
import subprocess
import re
import sys

def main():
    root = Path(__file__).resolve().parents[1]
    sources = json.loads((root / "upstream/sources.lock.json").read_text())["sources"]
    report = []
    for source in sources:
        ref = "refs/heads/" + source["branch"]
        row = {"name": source["name"], "pinned": source["commit"], "ref": ref}
        try:
            result = subprocess.run(
                ["git", "ls-remote", "--exit-code", source["url"], ref],
                capture_output=True, text=True, timeout=90, check=True)
            lines = result.stdout.strip().splitlines()
            if len(lines) != 1:
                raise ValueError("Expected exactly one remote ref")
            sha, actual_ref = lines[0].split()
            if actual_ref != ref or not re.fullmatch(r"[0-9a-f]{40}", sha):
                raise ValueError("Invalid remote ref")
            row.update(remote=sha, status="unchanged" if sha == source["commit"] else "changed")
        except (subprocess.SubprocessError, OSError, ValueError) as exc:
            row.update(status="error", error=str(exc))
        report.append(row)
    print(json.dumps(report, indent=2))
    return int(any(row["status"] == "error" for row in report))

if __name__ == "__main__":
    sys.exit(main())
