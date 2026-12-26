"""Back up, verify and recover a trusted, powered-off Lin-Win desktop disk."""
import argparse
from contextlib import ExitStack
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

if __package__:
    from . import installed_media, live_desktop as live
else:
    import installed_media, live_desktop as live

SIZE = 2 * 1024**3
DISK = "desktop.qcow2"
RECEIPT = "recovery.json"
SCHEMA = "linwin-desktop-recovery-1"


def run(*args):
    return subprocess.check_output(args, timeout=300, stdin=subprocess.DEVNULL)


def regular(file):
    if file.is_symlink() or not file.is_file():
        raise ValueError(f"expected a regular file: {file}")
    return file.resolve(strict=True)


def validate_metadata(info):
    body = info["format-specific"]["data"]
    if (info["format"] != "qcow2" or info["virtual-size"] != SIZE or
            info.get("backing-filename") or info.get("full-backing-filename") or
            info.get("snapshots") or info.get("encrypted") or info.get("dirty-flag") or
            body.get("data-file") or body.get("corrupt") or body.get("encrypt")):
        raise ValueError("expected a clean standalone 2 GiB desktop disk without snapshots")


def check(disk):
    disk = regular(disk)
    validate_metadata(json.loads(run("qemu-img", "info", "-f", "qcow2", "--output=json", disk)))
    # Never use -U (shared writes) or -r (repair). A busy or corrupt image fails.
    run("qemu-img", "check", "-f", "qcow2", "--output=json", disk)
    return live.digest(disk)


def verify(folder):
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("expected a backup directory")
    record = regular(folder / RECEIPT)
    if record.stat().st_size > 65536:
        raise ValueError("oversized recovery record")
    info = json.loads(record.read_text(encoding="utf-8"))
    digest = info["sha256"]
    disk = regular(folder / DISK)
    if (info["schema"] != SCHEMA or info["action"] != "backup" or
            not re.fullmatch("[0-9a-f]{64}", digest) or
            disk.stat().st_size != info["bytes"] or live.digest(disk) != digest):
        raise ValueError("backup bytes do not match the recovery record")
    if check(disk) != digest:
        raise ValueError("backup changed during verification")
    return digest


def publish(staged, output, report, bootable):
    """Claim a new directory. The receipt is linked only after the complete disk."""
    with ExitStack() as cleanup:
        output.mkdir(mode=0o700)
        cleanup.callback(output.rmdir)
        for name in (["start-desktop.sh", "start-desktop.cmd"] if bootable else []):
            source = Path(__file__).with_name(name)
            with (output / name).open("xb") as file:
                cleanup.callback((output / name).unlink)
                file.write(source.read_bytes())
        disk = output / DISK
        os.link(staged, disk)
        cleanup.callback(disk.unlink)
        record = staged.with_name(RECEIPT)
        record.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        os.link(record, output / RECEIPT)
        cleanup.pop_all()


def copy_disk(source, output, restore=False):
    """Keep immutable backup bytes separate from a writable recovered session."""
    if output.exists() or output.is_symlink():
        raise FileExistsError(output)
    if restore:
        digest = verify(source)
        disk = regular(source / DISK)
    else:
        disk = regular(source)
        digest = check(disk)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        staged = Path(temp) / DISK
        with disk.open("rb") as src, staged.open("xb") as dst:
            shutil.copyfileobj(src, dst, 1024 * 1024)
            dst.flush()
            os.fsync(dst.fileno())
        if check(staged) != digest or live.digest(disk) != digest:
            raise ValueError("source changed or copy incomplete")
        report = {"schema": SCHEMA, "action": "restore" if restore else "backup",
                  "sha256": digest, "bytes": staged.stat().st_size}
        publish(staged, output, report, restore)
        return report


def desktop_volume(raw):
    volume = installed_media.volume(raw)
    for path in live.LINKS:
        if installed_media.read_disk(volume, path.lstrip("/")) != live.START:
            raise ValueError(f"unrecognized desktop startup file: {path}")
    if b"DefaultOS=ReactOS" not in installed_media.read_disk(volume, "freeldr.ini").splitlines():
        raise ValueError("unexpected installed boot menu")
    return volume


def upgrade(source, output):
    """Update just the managed native tools in a separate bootable disk."""
    if output.exists() or output.is_symlink():
        raise FileExistsError(output)
    disk = regular(source)
    before = check(disk)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        work = Path(temp)
        raw, staged = work / "scratch.raw", work / DISK
        run("qemu-img", "convert", "-f", "qcow2", "-O", "raw", disk, raw)
        volume = desktop_volume(raw)
        system, payload = work / "system32", work / "native"
        system.mkdir()
        run("mcopy", "-i", volume, "::/Windows/system32/*.dll", system)
        compiler = live.compile_native("x64", payload)
        programs = live.check_programs(payload, system, "x64")
        expected = {name + ".exe" for name in live.PROGRAMS}
        if set(programs) != expected or not expected:
            raise ValueError("incomplete desktop payload")
        # No user paths, startup commands, kernel files or registry hives are targets.
        run("mcopy", "-o", "-i", volume, *(payload / name for name in sorted(expected)),
            "::/extras/linwin/")
        for name in expected:
            if installed_media.read_disk(volume, "extras/linwin/" + name) != (payload / name).read_bytes():
                raise ValueError("application read-back mismatch: " + name)
        desktop_volume(raw)
        run("qemu-img", "convert", "-c", "-f", "raw", "-O", "qcow2", raw, staged)
        digest = check(staged)
        run("qemu-img", "compare", "-f", "raw", "-F", "qcow2", raw, staged)
        if live.digest(disk) != before:
            raise ValueError("source changed during update")
        report = {"schema": SCHEMA, "action": "upgrade", "previous_sha256": before,
                  "sha256": digest, "bytes": staged.stat().st_size, "arch": "x64",
                  "mingw_gcc": compiler, "native": programs}
        publish(staged, output, report, True)
        return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    for action, source in (("backup", "disk"), ("verify", "folder"),
                           ("restore", "folder"), ("upgrade", "disk")):
        sub = commands.add_parser(action)
        sub.add_argument("source", type=Path, metavar=source)
        if action != "verify":
            sub.add_argument("output", type=Path, help="new directory on a hard-link capable volume")
    args = parser.parse_args()
    if args.action == "verify":
        print(verify(args.source))
    elif args.action == "upgrade":
        print(json.dumps(upgrade(args.source, args.output), indent=2))
    else:
        print(json.dumps(copy_disk(args.source, args.output, args.action == "restore"), indent=2))


if __name__ == "__main__":
    main()
