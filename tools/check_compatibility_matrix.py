import json
from pathlib import Path
p=Path(__file__).resolve().parents[1]/"docs/compatibility-matrix.json"
d=json.loads(p.read_text())
assert d["schema"]==1
ids=[x["id"] for x in d["targets"]]
assert len(ids)==len(set(ids))
for x in d["targets"]:
    if x["status"]=="verified":
        assert x.get("evidence"), "verified target requires evidence"
    elif x["status"]!="pending-integrated-validation":
        raise ValueError("unknown status")
print("Acceptance matrix structure valid; no compatibility inferred.")
