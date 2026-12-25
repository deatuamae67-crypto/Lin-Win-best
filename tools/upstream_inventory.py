"""Generate an SPDX 2.3 source inventory; not a complete binary SBOM."""
import json
from pathlib import Path
import uuid
from datetime import datetime, timezone

root = Path(__file__).resolve().parents[1]
lock = json.loads((root / "upstream/sources.lock.json").read_text())
packages = []
relationships = []
for i, source in enumerate(lock["sources"]):
    ident = f"SPDXRef-Source-{i}"
    packages.append({
        "name": source["name"],
        "SPDXID": ident,
        "versionInfo": source["commit"],
        "downloadLocation": "git+" + source["url"] + "@" + source["commit"],
        "filesAnalyzed": False,
        "licenseConcluded": "NOASSERTION",
        "licenseDeclared": "NOASSERTION",
        "copyrightText": "NOASSERTION"
    })
    relationships.append({"spdxElementId": "SPDXRef-DOCUMENT",
                          "relationshipType": "DESCRIBES",
                          "relatedSpdxElement": ident})
doc = {
    "spdxVersion": "SPDX-2.3",
    "dataLicense": "CC0-1.0",
    "SPDXID": "SPDXRef-DOCUMENT",
    "name": "Lin-Win-best upstream source inventory",
    "documentNamespace": "https://github.com/deatuamae67-crypto/Lin-Win-best/sbom/" + str(uuid.uuid4()),
    "creationInfo": {"created": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                     "creators": ["Tool: Lin-Win-best upstream_inventory.py"]},
    "packages": packages,
    "relationships": relationships
}
print(json.dumps(doc, indent=2))
