"""Check PE executable mitigation declarations, not runtime enforcement."""
import struct,sys,json
from pathlib import Path
def inspect(data):
    if len(data)<64 or data[:2]!=b'MZ':raise ValueError("DOS header")
    p=struct.unpack_from("<I",data,60)[0]
    if p+24>len(data) or data[p:p+4]!=b'PE\0\0':raise ValueError("PE header")
    size=struct.unpack_from("<H",data,p+20)[0]
    o=p+24
    if size<72 or o+size>len(data):raise ValueError("optional header")
    magic=struct.unpack_from("<H",data,o)[0]
    if magic not in (0x10b,0x20b):raise ValueError("optional magic")
    flags=struct.unpack_from("<H",data,o+70)[0]
    coff=struct.unpack_from("<H",data,p+22)[0]
    return {"aslr":bool(flags&0x40) and not bool(coff&1),"nx":bool(flags&0x100),"cfg_declared":bool(flags&0x4000),"high_entropy_declared":bool(flags&0x20)}
def main():
    failed=False
    for name in sys.argv[1:]:
        try:
            path=Path(name)
            if path.stat().st_size>128*1024*1024:raise ValueError("file too large")
            r=inspect(path.read_bytes())
            print(json.dumps({"file":name,**r}))
            failed |= not (r["aslr"] and r["nx"])
        except (ValueError,OSError,struct.error) as e:
            print(f"{name}: {e}",file=sys.stderr)
            failed=True
    return int(failed or len(sys.argv)<2)
if __name__=="__main__":sys.exit(main())
