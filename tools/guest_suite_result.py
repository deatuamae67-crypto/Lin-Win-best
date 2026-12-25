"""Check complete guest suite transcript; does not authenticate provenance."""
import argparse
import re
from pathlib import Path
EXPECTED = set("behavior storage network graphics audio device system_info opengl d3d memory performance desktop hardware_inventory volume_inventory power display_modes filesystem threading loopback restricted_native_launch".split())
def validate(text):
    tests=re.findall(r"^TEST=([a-z0-9_]+)\s*$",text,re.M)
    failures=re.findall(r"^LINWIN_SUITE_FAILURES=(\d+)\s*$",text,re.M)
    passes=re.findall(r"^LINWIN_SUITE_PASS\s*$",text,re.M)
    if set(tests)!=EXPECTED or len(tests)!=len(EXPECTED) or failures!=["0"] or len(passes)!=1:
        raise ValueError("incomplete or failing guest suite")
    if text.rfind("LINWIN_SUITE_PASS") < text.rfind("LINWIN_SUITE_FAILURES=") or text.rfind("LINWIN_SUITE_FAILURES=") < text.rfind("TEST="):
        raise ValueError("invalid result ordering")
if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("transcript",type=Path)
    validate(p.parse_args().transcript.read_text(encoding="utf-8"))
