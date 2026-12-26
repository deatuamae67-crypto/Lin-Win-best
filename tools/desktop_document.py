"""Return a Linux-processed document in a NEW, standalone Lin-Win desktop disk."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

if __package__:
    from . import linux_document, installed_media
else:
    import linux_document
    import installed_media

DOCUMENTS = "::/Users/Administrator/Documents/"


def name(value):
    # No wildcard expansion, drive names, mtools options, DOS devices or subfolders.
    if not re.fullmatch(r"[\w][\w -]{0,88}\.txt", value, re.IGNORECASE):
        raise ValueError("use a plain .txt basename in Documents")
    if value[:-4].endswith(" ") or re.fullmatch(
            r"(?i)(aux|prn|con|nul|(?:com|lpt)[0-9¹²³])\.txt", value):
        raise ValueError("invalid or reserved name")
    return DOCUMENTS + value


def run(*args):
    subprocess.run(args, check=True, timeout=180, stdin=subprocess.DEVNULL)


def process(disk, output, source, result, operation, kernel, busybox, helper,
            kernel_hash=linux_document.KERNEL_SHA256):
    old, new = name(source), name(result)
    if old.casefold() == new.casefold():
        raise ValueError("choose a new document name")
    if output.exists() or output.is_symlink() or disk.is_symlink() or not disk.is_file():
        raise ValueError("require a closed standalone disk and an unused output path")
    disk = disk.resolve(strict=True)
    metadata = json.loads(subprocess.check_output([
        "qemu-img", "info", "-f", "qcow2", "--output=json", disk], timeout=15))
    if (metadata.get("backing-filename") or metadata["virtual-size"] != 2 * 1024**3 or
            metadata["format-specific"]["data"].get("data-file")):
        raise ValueError("only a standalone 2 GiB Lin-Win test disk is supported")
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        tmp = Path(tmp)
        raw, rebuilt = tmp / "scratch.raw", tmp / "out.qcow2"
        run("qemu-img", "convert", "-f", "qcow2", "-O", "raw", disk, raw)
        volume = installed_media.volume(raw)
        existing = subprocess.check_output(
            ["mdir", "-a", "-b", "-i", volume, DOCUMENTS],
            text=True, timeout=15).splitlines()
        if result.casefold() in {item.rstrip("/").rsplit("/", 1)[-1].casefold() for item in existing}:
            raise FileExistsError(result)
        original, converted = tmp / "input", tmp / "result"
        run("mcopy", "-i", volume, old, original)
        job = linux_document.execute(kernel, busybox, helper, original,
                                     converted, operation, kernel_hash)
        # A colliding short name must not overwrite an existing entry either.
        run("mcopy", "-D", "s", "-i", volume, converted, new)
        for key, file in [(old, original), (new, converted)]:
            if installed_media.read_disk(volume, key[3:]) != file.read_bytes():
                raise ValueError("document read-back mismatch")
        run("qemu-img", "convert", "-c", "-f", "raw", "-O", "qcow2", raw, rebuilt)
        run("qemu-img", "check", "-f", "qcow2", rebuilt)
        run("qemu-img", "compare", "-f", "raw", "-F", "qcow2", raw, rebuilt)
        # Atomic publication on the output filesystem. Never replace an existing disk.
        os.link(rebuilt, output)
        return job


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("disk", type=Path, help="trusted, closed Lin-Win Desktop image")
    p.add_argument("new_disk", type=Path)
    p.add_argument("document")
    p.add_argument("new_document")
    p.add_argument("operation", choices=linux_document.OPERATIONS)
    p.add_argument("--kernel", required=True, type=Path)
    p.add_argument("--kernel-sha256", default=linux_document.KERNEL_SHA256)
    p.add_argument("--busybox", required=True, type=Path)
    p.add_argument("--helper", required=True, type=Path)
    a = p.parse_args()
    print("Validated guest job", process(a.disk, a.new_disk, a.document, a.new_document,
          a.operation, a.kernel, a.busybox, a.helper, a.kernel_sha256))
