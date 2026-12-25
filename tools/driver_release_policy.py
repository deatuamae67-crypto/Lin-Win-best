"""Verify signed release metadata against an externally maintained trust policy."""
import json
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from tools.driver_package_integrity import verify, unique_pairs

def verify_release(root, payload, signature, key_id, trusted_keys, minimum_versions):
    if key_id not in trusted_keys:
        raise ValueError("unknown or revoked signing key")
    Ed25519PublicKey.from_public_bytes(trusted_keys[key_id]).verify(signature, payload)
    release = json.loads(payload.decode("utf-8"), object_pairs_hook=unique_pairs)
    if not isinstance(release, dict) or set(release) != {"package", "sequence", "files"}:
        raise ValueError("invalid release schema")
    package, sequence = release["package"], release["sequence"]
    if not isinstance(package, str) or package not in minimum_versions:
        raise ValueError("unknown package")
    floor = minimum_versions[package]
    if type(sequence) is not int or type(floor) is not int or floor < 0 or not floor <= sequence < 2**63:
        raise ValueError("release sequence rejected")
    verify(root, release["files"])
    return package, sequence
