"""Check both the install manifest and exact PE and batch bytes inside a test ISO.

Uses libarchive with ISO9660 and CAB support. Only the expected members are
read, with size and entry limits. Does not execute or mount the image.
"""
import argparse
import ctypes as c
import ctypes.util
import hashlib
import json
import os
from pathlib import Path
import stat
import sys

if __package__:
    from .prepare_reactos_probe import RUN_ONCE, script
else:
    from prepare_reactos_probe import RUN_ONCE, script

MIB = 1024 * 1024
EXE = "linwin-probe.exe"
CMD = "regtest.cmd"
ISO_FILES = {"reactos.cab": 512 * MIB, "reactos.inf": 4 * MIB, "unattend.inf": MIB}


def digest(path):
    with path.open("rb") as f:
        h = hashlib.sha256()
        for block in iter(lambda: f.read(MIB), b""):
            h.update(block)
    return h.hexdigest()


def entries(source, kind, wanted):
    """Read selected entries from an ISO file or in-memory cabinet."""
    lib = c.CDLL(ctypes.util.find_library("archive") or "libarchive.so.13")
    ptr, string = c.c_void_p, c.c_char_p

    def api(name, result, *params):
        fn = getattr(lib, "archive_" + name)
        fn.argtypes, fn.restype = params, result
        return fn

    release = api("read_free", c.c_int, ptr)
    error = api("error_string", string, ptr)
    next_entry = api("read_next_header", c.c_int, ptr, c.POINTER(ptr))
    name = api("entry_pathname", string, ptr)
    size = api("entry_size", c.c_int64, ptr)
    mode = api("entry_filetype", c.c_uint, ptr)
    read = api("read_data", c.c_ssize_t, ptr, ptr, c.c_size_t)
    ar = api("read_new", ptr)()
    if not ar:
        raise OSError("Unable to create archive reader")

    def check(code):
        if code < 0:
            raise OSError((error(ar) or b"libarchive").decode(errors="replace"))

    found = {}
    count = 0
    try:
        check(api("read_support_format_" + kind, c.c_int, ptr)(ar))
        if kind == "iso9660":
            check(api("read_open_filename", c.c_int, ptr, string, c.c_size_t)(
                ar, os.fsencode(source), 65536))
        else:
            data = c.c_char_p(source)  # Keep CAB bytes alive until the reader is released.
            check(api("read_open_memory", c.c_int, ptr, ptr, c.c_size_t)(ar, data, len(source)))
        ent, buf = ptr(), c.create_string_buffer(65536)
        while True:
            status = next_entry(ar, c.byref(ent))
            if status == 1:  # ARCHIVE_EOF
                break
            check(status)
            count += 1
            if count > 100000:
                raise ValueError("Too many archive entries")
            path = (name(ent) or b"").decode("utf-8", "replace").replace("\\", "/")
            key = path.removeprefix("./").removesuffix(";1").casefold()
            if key not in wanted:
                continue
            if key in found or not stat.S_ISREG(mode(ent)):
                raise ValueError("Duplicate or irregular entry: " + key)
            length = size(ent)
            if not 0 <= length <= wanted[key]:
                raise ValueError("Invalid entry size: " + key)
            chunks = bytearray()
            while True:
                n = read(ar, buf, len(buf))
                check(n)
                if n == 0:
                    break
                if len(chunks) + n > length:
                    raise ValueError("Entry size exceeded: " + key)
                chunks.extend(buf.raw[:n])
            if len(chunks) != length:
                raise ValueError("Truncated file: " + key)
            found[key] = bytes(chunks)
    finally:
        release(ar)
    return count, found


def section(data, title):
    active = False
    for raw in data.decode("latin-1").splitlines():
        line = raw.partition(";")[0].strip().casefold()
        if line.startswith("["):
            active = line == "[" + title + "]"
        elif active and line:
            yield line


def mappings(data, title, key):
    out = []
    for line in section(data, title):
        k, sep, v = line.partition("=")
        if sep and k.strip() == key:
            out.append(v.strip().strip('"'))
    return out


def pe_matches(blob, arch):
    """Check the header signature and machine field only."""
    if len(blob) < 64 or blob[:2] != b"MZ":
        return False
    offset = int.from_bytes(blob[60:64], "little")
    machine = {"amd64": 0x8664, "i386": 0x14C}[arch]
    return (64 <= offset <= len(blob) - 24 and blob[offset:offset+4] == b"PE\0\0"
            and int.from_bytes(blob[offset+4:offset+6], "little") == machine)


def inspect(path, reference, run_id):
    expected = script(run_id)
    prefix = "amd64/"
    _, files = entries(path, "iso9660", {prefix + k: v for k, v in ISO_FILES.items()})
    missing = [k for k in ISO_FILES if prefix + k not in files]
    if missing:
        raise ValueError(f"Missing from ISO: {missing}")
    cab, inf, unattended = (files[prefix + k] for k in ISO_FILES)
    count, members = entries(cab, "cab", {CMD: MIB, EXE: 64*MIB})
    probe = members.get(EXE, b"")
    # ReactOS embeds its own copy of reactos.inf as reserved CAB header data.
    size = int.from_bytes(cab[36:38], "little")
    checks = {
        "gui_run_once": list(section(unattended, "guirunonce")) == [RUN_ONCE.casefold()],
        "cab_manifest": bool(cab[30] & 4) and size == len(inf) and cab[40:40+size] == inf,
        "bin_directory": mappings(inf, "directories", "7") == ["bin"],
        "script_inf": mappings(inf, "sourcefiles", CMD) == ["7"],
        "probe_inf": mappings(inf, "sourcefiles", EXE) == ["7"],
        "script_matches": members.get(CMD) == expected,
        "pe_machine": pe_matches(probe, "amd64"),
        "probe_matches": bool(probe) and digest(reference) == hashlib.sha256(probe).hexdigest(),
    }
    return {"run_id": run_id, "sha256_iso": digest(path), "sha256_exe": digest(reference),
            "cab_entries": count, "checks": checks, "passed": all(checks.values())}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("probe", type=Path)
    parser.add_argument("--run-id", required=True)
    args = parser.parse_args()
    try:
        result = inspect(args.iso, args.probe, args.run_id)
    except (OSError, ValueError, AttributeError) as exc:
        print(json.dumps({"error": str(exc), "passed": False}))
        return 2
    print(json.dumps(result, indent=2))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
