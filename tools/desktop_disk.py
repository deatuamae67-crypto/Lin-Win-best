"""Install the desktop into a new standalone qcow2 from a verified test VM."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

if __package__:
    from . import live_desktop as live
    from . import installed_media as media
else:
    import live_desktop as live
    import installed_media as media


def run(*args):
    subprocess.run(args, timeout=180, check=True)


def validate_guest(disk, reference, run_id, ports, negative=False):
    vol = media.volume(disk)
    if media.read_disk(vol, "Windows/bin/linwin-probe.exe") != reference.read_bytes():
        raise ValueError("guest PE changed")
    if media.read_disk(vol, "Windows/bin/regtest.cmd") != media.script(run_id, negative):
        raise ValueError("unexpected startup command")
    return media.verify_events(run_id, media.read_disk(vol, "LWSTART.TXT"),
                               media.read_disk(vol, "Windows/bin/LWPROBE.TXT"),
                               [p.read_bytes() for p in ports], negative)


def build(disk, reference, run_id, ports, out):
    if not disk.is_file() or disk.stat().st_size != 2 * 1024**3:
        raise ValueError("expected a closed 2 GiB test VM raw file")
    uart = validate_guest(disk, reference, run_id, ports)
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(dir=out) as folder:
        tmp = Path(folder)
        raw = tmp / "desktop.raw"
        # Explicit raw input. All writes are confined to the private copy.
        run("qemu-img", "convert", "-f", "raw", "-O", "raw", disk, raw)
        vol = media.volume(raw)
        system = tmp / "system32"
        system.mkdir()
        run("mcopy", "-i", vol, "::/Windows/system32/*.dll", system)
        for app in ("notepad", "calc", "mspaint"):
            run("mdir", "-i", vol, "::/Windows/system32/" + app + ".exe")
        payload = tmp / "programs"
        version = live.compile_native("x64", payload)
        programs = live.check_programs(payload, system, "x64")
        run("mmd", "-i", vol, "::/extras")
        run("mmd", "-i", vol, "::/extras/linwin")
        run("mcopy", "-i", vol, *sorted(payload.glob("*.exe")), "::/extras/linwin/")
        for name in programs:
            if media.read_disk(vol, "extras/linwin/" + name) != (payload / name).read_bytes():
                raise ValueError("disk payload mismatch for " + name)
        cmd = tmp / "LinWin.cmd"
        cmd.write_bytes(live.START)
        for path in live.LINKS:
            run("mcopy", "-n", "-i", vol, cmd, "::" + path)
            if media.read_disk(vol, path.lstrip("/")) != live.START:
                raise ValueError("desktop link mismatch")
        # Strip the test instrumentation from this copy only.
        for path in ("LWSTART.TXT", "Windows/bin/LWPROBE.TXT",
                     "Windows/bin/regtest.cmd", "Windows/bin/linwin-probe.exe"):
            run("mdel", "-i", vol, "::/" + path)
        image = tmp / "desktop.qcow2"
        run("qemu-img", "convert", "-f", "raw", "-O", "qcow2", "-c", raw, image)
        run("qemu-img", "check", "-f", "qcow2", image)
        run("qemu-img", "compare", "-f", "raw", "-F", "qcow2", raw, image)
        report = {"arch": "x64", "uart": uart, "sha256": live.digest(image),
                  "mingw_gcc": version, "native": programs, "run_id": run_id,
                  "probe_sha256": live.digest(reference)}
        (out / "build.json").write_text(json.dumps(report, indent=2) + "\n")
        image.rename(out / image.name)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("disk", type=Path)
    p.add_argument("reference", type=Path)
    p.add_argument("run_id")
    p.add_argument("ports", nargs=2, type=Path)
    p.add_argument("out", type=Path)
    opt = p.parse_args()
    build(opt.disk, opt.reference, opt.run_id, opt.ports, opt.out)
