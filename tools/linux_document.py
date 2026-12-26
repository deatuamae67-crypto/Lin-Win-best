"""Send a single selected file to a diskless, offline Linux x64 guest."""
import argparse
import codecs
import gzip
import hashlib
from pathlib import Path
import secrets
import stat
import struct
import subprocess
import tempfile

KERNEL_SHA256 = "33bd4f6bd001900de3bf4b3f2e1f77d7a6546b9d3224467c3f80d7a5904e8876"
OPERATIONS = {
    "uppercase": [b"/bin/tr", b"a-z", b"A-Z"],
    "lowercase": [b"/bin/tr", b"A-Z", b"a-z"],
    "bytes": [b"/bin/wc", b"-c"],
    "lines": [b"/bin/wc", b"-l"],
    "sha256": [b"/bin/sha256sum"],
    "unix-text": [b"/bin/dos2unix"],
    "windows-text": [b"/bin/unix2dos"],
}
LIMIT = 24 * 1024
INIT = b"""#!/bin/busybox sh
/bin/busybox stty -F /dev/ttyS1 115200 raw -echo || exit 1
/bin/guest-document >/dev/ttyS1 || exit 2
/bin/busybox echo LINWIN_DOCUMENT_COMPLETE
/bin/busybox poweroff -f
"""


def prepare(data, operation):
    """Return guest stdin, independently expected stdout and a host output prefix."""
    if len(data) > LIMIT:
        raise ValueError("document exceeds 24 KiB")
    prefix = b""
    if operation in ("unix-text", "windows-text"):
        if data.startswith((codecs.BOM_UTF32_LE, codecs.BOM_UTF32_BE)):
            raise ValueError("UTF-32 is unsupported")
        utf16 = data.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE))
        text = data.decode("utf-16" if utf16 else "utf-8-sig", errors="strict")
        if "\0" in text or "\r" in text.replace("\r\n", "") or text.startswith("\ufeff"):
            raise ValueError("ambiguous text, embedded NUL or bare carriage return")
        data = text.encode("utf-8")
        expected = data.replace(b"\r\n", b"\n")
        if operation == "windows-text":
            expected = expected.replace(b"\n", b"\r\n")
            prefix = codecs.BOM_UTF8
    elif operation == "uppercase":
        expected = data.upper()
    elif operation == "lowercase":
        expected = data.lower()
    elif operation == "lines":
        expected = str(data.count(b"\n")).encode() + b"\n"
    elif operation == "bytes":
        expected = str(len(data)).encode() + b"\n"
    elif operation == "sha256":
        expected = hashlib.sha256(data).hexdigest().encode() + b"  -\n"
    else:
        raise ValueError("unsupported operation")
    if len(data) > LIMIT or len(prefix) + len(expected) > LIMIT:
        raise ValueError("converted document exceeds 24 KiB")
    return data, expected, prefix


def request(number, operation):
    args = OPERATIONS[operation]
    frame = struct.pack("<BQH", 1, number, len(args))
    for arg in args:
        frame += struct.pack("<I", len(arg)) + arg
    return struct.pack("<I", len(frame)) + frame


def response(number, frame):
    if not 25 <= len(frame) <= 65540:
        raise ValueError("invalid guest frame length")
    size, version, echoed, code, stdout, stderr = struct.unpack_from("<IBQiII", frame)
    if (size != len(frame)-4 or version != 1 or echoed != number or
            stdout+stderr != size-21 or stdout > LIMIT):
        raise ValueError("mismatched or incomplete response")
    if code or stderr:
        raise ValueError(f"guest failed with status {code} and {stderr} stderr bytes")
    return frame[25:]


def initramfs(busybox, helper, document, job):
    # Fixed paths, including device nodes, in a rootless newc archive.
    if len(document) > LIMIT:
        raise ValueError("document too large")
    buf = bytearray()

    def member(name, mode, data=b"", major=0, minor=0):
        name = name.encode("ascii") + b"\0"
        fields = (len(buf)+1, mode, 0, 0, 1, 0, len(data), 0, 0,
                  major, minor, len(name), 0)
        buf.extend(b"070701" + b"".join(b"%08x" % n for n in fields) + name)
        buf.extend(b"\0" * (-len(buf) % 4))
        buf.extend(data)
        buf.extend(b"\0" * (-len(buf) % 4))

    for name in ("bin", "dev"):
        member(name, stat.S_IFDIR | 0o755)
    for name, major, minor in [("console", 5, 1), ("null", 1, 3), ("ttyS1", 4, 65)]:
        member("dev/"+name, stat.S_IFCHR | 0o600, major=major, minor=minor)
    for name, data in [("bin/busybox", busybox), ("bin/guest-document", helper), ("init", INIT)]:
        member(name, stat.S_IFREG | 0o755, data)
    member("input", stat.S_IFREG | 0o400, document)
    member("request", stat.S_IFREG | 0o400, job)
    member("TRAILER!!!", 0)
    return gzip.compress(buf, mtime=0)


def execute(kernel, busybox, helper, source, dest, operation, kernel_hash=KERNEL_SHA256):
    if dest.exists() or dest.is_symlink() or not source.is_file():
        raise ValueError("choose a regular input and an unused output path")
    with source.open("rb") as f:
        data = f.read(LIMIT+1)
    data, expected, prefix = prepare(data, operation)
    with kernel.open("rb") as f:
        if hashlib.file_digest(f, "sha256").hexdigest() != kernel_hash:
            raise ValueError("kernel digest mismatch")
    number = secrets.randbits(64) or 1
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        archive = initramfs(busybox.read_bytes(), helper.read_bytes(),
                            data, request(number, operation))
        (root / "ram.gz").write_bytes(archive)
        cmd = ["qemu-system-x86_64", "-machine", "pc", "-accel", "tcg", "-m", "512",
               "-nic", "none", "-display", "none", "-monitor", "none", "-no-reboot",
               "-serial", "file:boot.log", "-serial", "file:response.bin",
               "-kernel", str(kernel.resolve()), "-initrd", "ram.gz",
               "-append", "console=ttyS0 rdinit=/init quiet panic=1"]
        subprocess.run(cmd, check=True, timeout=120, cwd=root, stdin=subprocess.DEVNULL)
        boot = (root / "boot.log").read_bytes()
        reply = root / "response.bin"
        if boot.splitlines().count(b"LINWIN_DOCUMENT_COMPLETE") != 1 or reply.stat().st_size > 65540:
            raise RuntimeError("no valid Linux completion signal: " + repr(boot[-500:]))
        result = response(number, reply.read_bytes())
        if result != expected:
            raise ValueError("unexpected utility output")
    with dest.open("xb") as target:
        target.write(prefix + result)
    return number


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("operation", choices=OPERATIONS)
    p.add_argument("input", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--kernel", required=True, type=Path)
    p.add_argument("--kernel-sha256", default=KERNEL_SHA256)
    p.add_argument("--busybox", required=True, type=Path, help="trusted static x86_64 BusyBox")
    p.add_argument("--helper", required=True, type=Path, help="trusted static guest-document binary")
    a = p.parse_args()
    ident = execute(a.kernel, a.busybox, a.helper, a.input, a.output, a.operation, a.kernel_sha256)
    print(f"Validated Linux job {ident}, exit 0")
