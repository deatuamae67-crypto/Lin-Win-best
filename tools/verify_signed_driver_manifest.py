"""Host-side Ed25519 manifest verification with an externally trusted public key."""
import argparse
import json
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from cryptography.exceptions import InvalidSignature
from tools.driver_package_integrity import verify, unique_pairs

def verify_signed(root, manifest_bytes, signature, public_key):
    Ed25519PublicKey.from_public_bytes(public_key).verify(signature, manifest_bytes)
    verify(root, json.loads(manifest_bytes.decode("utf-8"), object_pairs_hook=unique_pairs))

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("root", "manifest", "signature", "public_key"):
        parser.add_argument(name)
    args = parser.parse_args()
    try:
        verify_signed(args.root, Path(args.manifest).read_bytes(),
                      Path(args.signature).read_bytes(), Path(args.public_key).read_bytes())
    except (OSError, ValueError, TypeError, InvalidSignature) as exc:
        parser.exit(1, "Verification failed: " + type(exc).__name__ + "\n")
    print("Signed manifest and package inventory verified against supplied key.")

if __name__ == "__main__":
    main()
