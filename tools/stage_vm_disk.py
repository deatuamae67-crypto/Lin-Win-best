"""Inject only into a disposable bootcdregtest build tree."""
import argparse
from pathlib import Path
import re
import shutil
import uuid

PROBE = "linwin-probe.exe"
RULE = ('add_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/linwin-probe.exe '
        'DESTINATION reactos/bin FOR bootcd regtest)')


def script(run_id, negative=False):
    if not re.fullmatch(r"[a-f0-9]{32}", run_id):
        raise ValueError("invalid run ID")
    flag = " --negative" if negative else ""
    return (
        "@echo off\r\n"
        f'echo LINWIN {run_id} START>"%SystemDrive%\\LWSTART.TXT"\r\n'
        'if not exist "%SystemRoot%\\bin\\linwin-probe.exe" exit /b 127\r\n'
        f'"%SystemRoot%\\bin\\linwin-probe.exe" --installed {run_id}{flag}\r\n'
        'exit /b %errorlevel%\r\n'
    ).encode("ascii")


def prepare(root, probe, run_id, negative=False):
    data = root / "boot/bootdata"
    cmake = data / "CMakeLists.txt"
    cmd = data / "bootcdregtest/regtest.cmd"
    unattend = data / "bootcdregtest/unattend.inf"
    lines = cmake.read_text(encoding="utf-8")
    if PROBE in lines or (data / PROBE).exists() or not probe.is_file():
        raise ValueError("need a fresh staging tree and a built probe")
    old = unattend.read_bytes()
    marker = b'%SystemRoot%\\system32\\cmd.exe /c "regtest.cmd"'
    if old.count(marker) != 1 or not cmd.is_file():
        raise ValueError("unrecognized regression setup")
    sif = data / "txtsetup.sif"
    debug = b'SetupDebugOptions = "/DEBUG /KDSERIAL /DEBUGPORT=COM1 /FIRSTCHANCE"'
    settings = sif.read_bytes()
    if settings.count(debug) != 1:
        raise ValueError("unrecognized setup debugger options")
    payload = script(run_id, negative)
    sif.write_bytes(settings.replace(debug, b'SetupDebugOptions = "/NODEBUG"'))
    shutil.copyfile(probe, data / PROBE)
    cmd.write_bytes(payload)
    unattend.write_bytes(old.replace(marker, b'%SystemRoot%\\system32\\cmd.exe /c %SystemRoot%\\bin\\regtest.cmd'))
    # Only the bootcd arm of the pinned add_cd_file appends to reactos.dff.cmake.
    with cmake.open("a", encoding="utf-8") as f:
        f.write("\n" + RULE + "\n")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("root", type=Path)
    p.add_argument("probe", type=Path)
    p.add_argument("--run-id", default=uuid.uuid4().hex)
    p.add_argument("--negative", action="store_true")
    args = p.parse_args()
    prepare(args.root, args.probe, args.run_id, args.negative)
    print(args.run_id)


if __name__ == "__main__":
    main()
