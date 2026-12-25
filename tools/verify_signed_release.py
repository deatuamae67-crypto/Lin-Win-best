"""Verify detached Ed25519 signature with a separately trusted public key."""
import argparse, subprocess, json
from pathlib import Path
from release_manifest import inventory
def verify(root,manifest,signature,key):
    if any(p.resolve().is_relative_to(root.resolve()) for p in (manifest,signature,key)):
        raise ValueError("metadata and trusted key must be outside payload")
    subprocess.run(["openssl","pkeyutl","-verify","-pubin","-inkey",str(key),"-rawin","-in",str(manifest),"-sigfile",str(signature)],check=True,timeout=30)
    if json.loads(manifest.read_text())!=inventory(root):
        raise ValueError("payload mismatch")
if __name__=="__main__":
    p=argparse.ArgumentParser()
    for name in ("root","manifest","signature","key"): p.add_argument(name,type=Path)
    a=p.parse_args()
    verify(a.root,a.manifest,a.signature,a.key)
