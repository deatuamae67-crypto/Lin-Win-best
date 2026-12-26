"""Stage the installed probe in a disposable, pinned ReactOS checkout."""
import argparse
from pathlib import Path
import re
import shutil

# bootcdregtest shares the bootcd cabinet. The regtest-only branch handles
# NO_CAB files, but will not add this compressed PE at the pinned revision.
INCLUDE = ("add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/linwin-probe.exe "
           "DESTINATION reactos/bin FOR bootcd regtest)")
RUN_ONCE = r'%SystemRoot%\system32\cmd.exe /c "%SystemRoot%\bin\regtest.cmd"'


def script(run_id):
    if not re.fullmatch(r"[a-zA-Z0-9_-]{1,64}", run_id):
        raise ValueError("Invalid probe identifier")
    # Keep a transcript on the disposable FAT partition even with debug output off.
    # Require the program's own banner in addition to the exit status on the host.
    lines = [
        "@echo off",
        r"set LWLOG=C:\LWPROBE.LOG",
        f">%LWLOG% echo BEGIN {run_id}",
        f"dbgprint LINWIN_NT_PROBE_BEGIN_{run_id}",
        r'if not exist "%SystemRoot%\bin\linwin-probe.exe" goto missing',
        ">>%LWLOG% echo PRESENT",
        r'"%SystemRoot%\bin\linwin-probe.exe" >>%LWLOG% 2>&1',
        "set LWRC=%ERRORLEVEL%",
        ">>%LWLOG% echo EXIT %LWRC%",
        'if not "%LWRC%"=="0" goto failed',
        f">>%LWLOG% echo END {run_id} PASS",
        f"dbgprint LINWIN_NT_PROBE_PASSED_{run_id}",
        "goto done",
        ":missing",
        ">>%LWLOG% echo MISSING",
        ":failed",
        f">>%LWLOG% echo END {run_id} FAIL",
        f"dbgprint LINWIN_NT_PROBE_FAILED_{run_id}",
        ":done",
    ]
    return ("\r\n".join(lines) + "\r\n").encode("ascii")


def prepare(root, probe, run_id):
    cmd = script(run_id)
    data = root / "boot/bootdata"
    reg = data / "bootcdregtest"
    cmake = data / "CMakeLists.txt"
    inf = reg / "unattend.inf"
    settings = inf.read_bytes()
    original = rb'(?im)^%SystemRoot%\\system32\\cmd\.exe /c "regtest\.cmd"(?=\r?$)'
    settings = re.sub(original, lambda _: RUN_ONCE.encode("ascii"), settings)
    if settings.splitlines().count(RUN_ONCE.encode("ascii")) != 1:
        raise ValueError("Unexpected GuiRunOnce command in the upstream checkout")
    body = cmake.read_bytes()
    if b"linwin-probe.exe" in body and INCLUDE.encode() not in body.splitlines():
        raise ValueError("Conflicting cabinet entry")
    shutil.copyfile(probe, data / "linwin-probe.exe")
    (reg / "regtest.cmd").write_bytes(cmd)
    inf.write_bytes(settings)
    if INCLUDE.encode() not in body.splitlines():
        cmake.write_bytes(body + b"\n" + INCLUDE.encode() + b"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("probe", type=Path)
    parser.add_argument("--run-id", required=True)
    args = parser.parse_args()
    prepare(args.root, args.probe, args.run_id)
