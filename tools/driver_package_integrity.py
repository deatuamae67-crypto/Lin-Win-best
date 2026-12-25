"""Check a staged driver package against an independently trusted SHA-256 manifest."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re

def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate manifest key: " + key)
        result[key] = value
    return result

def verify(root, manifest):
    root = Path(root).resolve(strict=True)
    if not root.is_dir() or not isinstance(manifest, dict) or not manifest:
        raise ValueError("invalid package or manifest")
    expected = {}
    for name, digest in manifest.items():
        if not isinstance(name, str) or name == '.':
            raise ValueError('invalid filename')
        path = PurePosixPath(name)
        for part in path.parts:
            if re.fullmatch(r'(?i)(CON|PRN|AUX|NUL|COM[1-9¹²³]|LPT[1-9¹²³])', part.split('.')[0].rstrip(' ')) or any(ord(ch)<32 or ch in '<>"|?*' for ch in part):
                raise ValueError('reserved Windows filename')
        if not name or path.is_absolute() or path.as_posix() != name or any(x in ("..", ".") or ":" in x or x.endswith((" ", ".")) for x in path.parts) or "\\" in name:
            raise ValueError("unsafe path")
        if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-f]{64}", digest):
            raise ValueError("invalid digest")
        if name.casefold() in expected:
            raise ValueError("case collision")
        expected[name.casefold()] = (name, digest)
    seen = set()
    for path in root.rglob("*"):
        if path.is_symlink() or getattr(path, "is_junction", lambda: False)():
            raise ValueError("links not permitted")
        if path.is_dir():
            continue
        if not path.is_file():
            raise ValueError("nonregular file")
        name = path.relative_to(root).as_posix()
        key = name.casefold()
        if key in seen or key not in expected or expected[key][0] != name:
            raise ValueError("unexpected file: " + name)
        seen.add(key)
        h = hashlib.sha256()
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                h.update(chunk)
        if h.hexdigest() != expected[key][1]:
            raise ValueError("hash mismatch: " + name)
    if seen != set(expected):
        raise ValueError("missing files")

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root")
    parser.add_argument("manifest")
    args = parser.parse_args()
    try:
        verify(args.root, json.loads(Path(args.manifest).read_text(encoding="utf-8"), object_pairs_hook=unique_pairs))
    except (OSError, ValueError, TypeError) as exc:
        parser.exit(1, str(exc) + "\n")
    print("Package inventory and SHA-256 hashes match; authenticity not established.")

if __name__ == "__main__":
    main()
