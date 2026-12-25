"""Bounded metadata-only ZIP package inspection; never extract or execute."""
import argparse,json,zipfile,stat
from pathlib import Path,PurePosixPath
def inspect(path):
    if path.stat().st_size>512*1024*1024: raise ValueError("inspection size limit")
    with zipfile.ZipFile(path) as z:
        entries=z.infolist()
        if len(entries)>50000: raise ValueError("entry limit")
        names=set()
        for e in entries:
            n=e.filename
            if n.startswith("/") or "\\" in n or ":" in n or ".." in PurePosixPath(n).parts or n in names or stat.S_ISLNK(e.external_attr>>16):
                raise ValueError("unsafe or duplicate entry")
            names.add(n)
        apk="AndroidManifest.xml" in names
        ipa=any(len(n.split("/"))==3 and n.startswith("Payload/") and n.split("/")[1].endswith(".app") and n.endswith("/Info.plist") for n in names)
        kind="ambiguous" if apk and ipa else "APK candidate" if apk else "IPA candidate" if ipa else "other ZIP"
        abis=sorted({n.split("/")[1] for n in names if n.startswith("lib/") and len(n.split("/"))>=3 and n.endswith(".so")})
        return {"kind":kind,"android_native_abis":abis,"signature_verified":False,"execution_authorized":False}
if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("file",type=Path)
    print(json.dumps(inspect(p.parse_args().file),indent=2))
