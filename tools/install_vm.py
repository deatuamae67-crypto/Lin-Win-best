"""Install a dedicated amd64 regression CD in an empty VM, then build a desktop disk."""
import argparse
import json
from pathlib import Path
import subprocess
import time

if __package__:
    from . import desktop_disk as desktop
    from . import installed_media as media
else:
    import desktop_disk as desktop
    import installed_media as media


def vm_args(cpus, cd=None):
    if cpus not in (1, 2):
        raise ValueError("use 1 or 2 vCPUs")
    args = ["qemu-system-x86_64", "-accel", "tcg", "-m", "1024", "-smp", str(cpus),
            "-nic", "none", "-display", "none", "-monitor", "none",
            "-drive", "file=disk.raw,format=raw,if=ide,index=0"]
    phase = "install" if cd else "boot"
    for channel in (1, 2):
        args.extend(["-serial", f"file:{phase}-uart{channel}.log"])
    if cd:
        return args + ["-cdrom", str(cd.resolve(strict=True)), "-boot", "order=c,once=d", "-no-reboot"]
    return args + ["-boot", "order=c"]


def wait_for_application(out, run_id, ports, args, timeout):
    end = f"LINWIN {run_id} END".encode("ascii")
    with (out / "boot.stderr").open("wb") as errors, subprocess.Popen(
            args, cwd=out, stdin=subprocess.DEVNULL, stderr=errors) as vm:
        try:
            until = time.monotonic() + timeout
            while time.monotonic() < until:
                if vm.poll() is not None:
                    raise RuntimeError("guest exited before probe completion")
                if any(p.is_file() and end in p.read_bytes().splitlines() for p in ports):
                    # Allow the RunOnce command to unwind and the FAT driver to flush.
                    time.sleep(8)
                    return
                time.sleep(1)
            raise TimeoutError("no run-specific completion on either guest UART")
        finally:
            if vm.poll() is None:
                vm.terminate()
                try:
                    vm.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    vm.kill()
                    vm.wait()


def install(image, reference, run_id, out, cpus=1, negative=False):
    if not image.is_file() or not reference.is_file():
        raise ValueError("require regular input files")
    report = media.verify_media(image, reference, run_id, negative)
    out.mkdir(parents=True, exist_ok=False)
    disk = out / "disk.raw"
    ports = [out / f"boot-uart{n}.log" for n in (1, 2)]
    with disk.open("xb") as f:
        f.truncate(2 * 1024**3)
    report.update(run_id=run_id, cpus=cpus, negative=negative, validated=False,
                  install_command=vm_args(cpus, image), disk_command=vm_args(cpus))
    start = time.monotonic()
    try:
        with (out / "install.stderr").open("wb") as log:
            subprocess.run(report["install_command"], cwd=out, check=True, timeout=600,
                           stdin=subprocess.DEVNULL, stderr=log)
        media.prepare_disk(disk, reference, run_id, negative, out)
        report["copied"] = True
        wait_for_application(out, run_id, ports, report["disk_command"], 900)
        report["uart"] = desktop.validate_guest(disk, reference, run_id, ports, negative)
        report["validated"] = True
        report["guest_exit"] = 73 if negative else 0
        if not negative:
            desktop.build(disk, reference, run_id, ports, out / "desktop")
    finally:
        report["seconds"] = round(time.monotonic() - start, 1)
        (out / "install.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("iso", type=Path)
    p.add_argument("reference", type=Path)
    p.add_argument("run_id")
    p.add_argument("out", type=Path, help="must not exist")
    p.add_argument("--cpus", type=int, choices=[1, 2], default=1)
    p.add_argument("--negative", action="store_true", help="expect 73 and never build a desktop")
    args = p.parse_args()
    install(args.iso, args.reference, args.run_id, args.out, args.cpus, args.negative)
