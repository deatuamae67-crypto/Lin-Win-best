"""Check the staged test ISO and the closed, freshly installed FAT disk."""
from pathlib import Path
import hashlib
import re
import struct
import subprocess
import tempfile

if __package__:
    from .stage_vm_disk import PROBE, script
    from .pe_security_gate import inspect
else:
    from stage_vm_disk import PROBE, script
    from pe_security_gate import inspect


def read_member(archive, name):
    return subprocess.check_output(["bsdtar", "-xOf", archive, name], timeout=60)


def verify_media(image, reference, run_id, negative):
    cmd = script(run_id, negative)
    exe = reference.read_bytes()
    inspect(exe)
    header = struct.unpack_from("<I", exe, 60)[0]
    if exe[header + 4:header + 6] != b"\x64\x86":
        raise ValueError("expected an amd64 PE")
    inf = read_member(image, "amd64/reactos.inf").replace(b"\r", b"")
    if not re.search(rb"(?m)^7\s*=\s*bin$", inf) or any(
            inf.splitlines().count(k) != 1 for k in (b"regtest.cmd=7", b"linwin-probe.exe=7")):
        raise ValueError("required files missing from bin in reactos.inf")
    unattended = read_member(image, "amd64/unattend.inf").splitlines()
    if (b"[GuiRunOnce]" not in unattended or
            br"%SystemRoot%\system32\cmd.exe /c %SystemRoot%\bin\regtest.cmd" not in unattended):
        raise ValueError("invalid test startup")
    with tempfile.TemporaryDirectory() as work:
        cab = Path(work) / "reactos.cab"
        with cab.open("wb") as stream:
            subprocess.run(["bsdtar", "-xOf", image, "amd64/reactos.cab"],
                           stdout=stream, timeout=60, check=True)
        if read_member(cab, PROBE) != exe or read_member(cab, "regtest.cmd") != cmd:
            raise ValueError("stale or incorrect test payload")
    with image.open("rb") as stream:
        return {"sha256_iso": hashlib.file_digest(stream, "sha256").hexdigest(),
                "sha256_pe": hashlib.sha256(exe).hexdigest()}


def volume(disk):
    with disk.open("rb") as stream:
        mbr = stream.read(512)
    if mbr[510:] != b"\x55\xaa" or mbr[450] not in {4, 6, 11, 12, 14}:
        raise ValueError("missing primary FAT partition")
    first, count = struct.unpack_from("<II", mbr, 454)
    if first < 1 or count == 0 or (first + count) * 512 > disk.stat().st_size:
        raise ValueError("invalid partition bounds")
    return f"{disk.resolve()}@@{first * 512}"


def read_disk(vol, path):
    return subprocess.check_output(["mtype", "-i", vol, "::/" + path], timeout=15)


def normal_menu(data):
    # The unmodified debug build waits for a debugger on COM1.
    if b"[ReactOS]" not in data.splitlines() or data.splitlines().count(
            b"DefaultOS=ReactOS_Debug") != 1:
        raise ValueError("unexpected installed FreeLoader menu")
    return data.replace(b"DefaultOS=ReactOS_Debug", b"DefaultOS=ReactOS", 1)


def prepare_disk(disk, reference, run_id, negative, out):
    vol = volume(disk)
    if read_disk(vol, "Windows/bin/" + PROBE) != reference.read_bytes():
        raise ValueError("installed PE mismatch")
    if read_disk(vol, "Windows/bin/regtest.cmd") != script(run_id, negative):
        raise ValueError("installed command mismatch")
    before = read_disk(vol, "freeldr.ini")
    after = normal_menu(before)
    (out / "original.ini").write_bytes(before)
    menu = out / "normal.ini"
    menu.write_bytes(after)
    for args in (["mattrib", "-i", vol, "-s", "-h", "-r"],
                 ["mcopy", "-o", "-i", vol, menu],
                 ["mattrib", "-i", vol, "+s", "+h"]):
        subprocess.run([*args, "::/freeldr.ini"], check=True, timeout=15)
    if read_disk(vol, "freeldr.ini") != after:
        raise ValueError("failed to set normal boot")
    return vol


def markers(run_id, code):
    if not re.fullmatch(r"[a-f0-9]{32}", run_id):
        raise ValueError("invalid run ID")
    return [f"LINWIN {run_id} {msg}".encode("ascii") for msg in ("BEGIN", f"EXIT {code}", "END")]


def verify_events(run_id, start, disk, ports, negative=False):
    expected = markers(run_id, 73 if negative else 0)
    if start.strip() != f"LINWIN {run_id} START".encode("ascii"):
        raise ValueError("RunOnce not confirmed for this installation")
    if disk.splitlines() != expected:
        raise ValueError("guest application exit or disk record mismatch")
    # The guest can enumerate the two emulated UARTs in either order.
    # Require exactly one complete channel. Never concatenate partial events.
    channels = [[line for line in p.splitlines() if b"LINWIN" in line] for p in ports]
    if [lines for lines in channels if lines] != [expected]:
        raise ValueError("serial transport mismatch")
    return channels.index(expected) + 1
