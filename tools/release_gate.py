"""Reject release candidates without explicit, image-bound acceptance evidence."""
import json,re,sys
REQUIRED=("boot_to_desktop","native_process","storage_io","network_io","input","graphics","isolation","signed_update","rollback","performance","physical_hardware")
def validate(d):
    if not isinstance(d,dict):return False
    if not re.fullmatch(r"[0-9a-f]{64}",str(d.get("image_sha256",""))):return False
    if d.get("architecture") not in ("x86","x64"):return False
    checks=d.get("checks",{})
    if not isinstance(checks,dict):return False
    return all(isinstance(checks.get(k),dict) and checks[k].get("passed") is True and isinstance(checks[k].get("evidence"),str) and checks[k]["evidence"].strip() and checks[k].get("image_sha256")==d["image_sha256"] for k in REQUIRED)
if __name__=="__main__":
    with open(sys.argv[1],encoding="utf-8") as f:d=json.load(f)
    sys.exit(0 if validate(d) else 1)
