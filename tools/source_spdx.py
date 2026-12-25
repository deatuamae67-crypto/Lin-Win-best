"""Generate a preliminary SPDX 2.3 source dependency document."""
import datetime
import json
from dependency_inventory import inventory

def document(inv):
    commit = inv["source_commit"]
    packages = []
    relationships = []
    for i, dep in enumerate(inv["dependencies"]):
        ident = "SPDXRef-Dependency-" + str(i)
        packages.append({"SPDXID": ident, "name": dep["path"],
                         "versionInfo": dep["commit"], "downloadLocation": "NOASSERTION",
                         "filesAnalyzed": False, "licenseConcluded": "NOASSERTION",
                         "licenseDeclared": "NOASSERTION", "copyrightText": "NOASSERTION"})
        relationships.append({"spdxElementId": "SPDXRef-DOCUMENT",
                              "relationshipType": "DESCRIBES", "relatedSpdxElement": ident})
    return {"spdxVersion": "SPDX-2.3", "dataLicense": "CC0-1.0",
            "SPDXID": "SPDXRef-DOCUMENT", "name": "Lin-Win source pins " + commit,
            "documentNamespace": "https://github.com/deatuamae67-crypto/Lin-Win-best/spdx/source/" + commit,
            "creationInfo": {"created": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                             "creators": ["Tool: LinWin-source-spdx-1"]},
            "packages": packages, "relationships": relationships,
            "comment": "Direct source submodule pins only; not a binary release SBOM."}

if __name__ == "__main__":
    print(json.dumps(document(inventory()), indent=2))
