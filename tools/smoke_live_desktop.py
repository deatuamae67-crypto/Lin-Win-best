"""Drive the English Live CD wizard and exercise real GUI windows in diskless QEMU."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time


def detect(stage, words):
    text = " ".join(words.lower().split())
    if stage == "locale":
        return "keyboard layout" in text and "next" in text
    if stage == "live":
        return "run reactos live cd" in text and "install reactos" in text
    if stage == "launcher":
        return "files" in text and "settings" in text and "processes" in text and "network" in text
    if stage == "files":
        return "new folder" in text and "rename" in text and "properties" in text and "paste" in text
    raise ValueError(stage)


def recognize(source, dest):
    subprocess.run(["convert", source, "-resize", "200%", "-colorspace", "gray", dest],
                   check=True, timeout=10)
    return subprocess.check_output(
        ["tesseract", dest, "stdout", "-l", "eng", "--psm", "6"],
        text=True, timeout=30, stderr=subprocess.DEVNULL,
        env={**os.environ, "OMP_THREAD_LIMIT": "1"})


def qmp(vm, cmd, **args):
    vm.stdin.write(json.dumps({"execute": cmd, "arguments": args}) + "\n")
    vm.stdin.flush()
    while True:
        reply = vm.stdout.readline()
        if not reply:
            raise RuntimeError("VM disconnected")
        obj = json.loads(reply)
        if "error" in obj:
            raise RuntimeError(obj["error"])
        if "return" in obj:
            return obj["return"]


def open_files(vm):
    # Leave enough time for keyboard release under TCG. Escape clears a
    # partial query if the guest previously received a repeated character.
    for key in ("esc", "ctrl-f", "f", "i", "l", "ret"):
        qmp(vm, "send-key", keys=[{"type": "qcode", "data": k}
                                  for k in key.split("-")], **{"hold-time": 65})
        time.sleep(0.7)


def test_vm(image, out, seconds, cpu, ovmf=None):
    out.mkdir(parents=True, exist_ok=False)
    args = ["qemu-system-x86_64", "-machine", "pc", "-accel", "tcg", "-cpu", cpu,
            "-m", "1024", "-smp", "1", "-vga", "std", "-no-reboot", "-nic", "none",
            "-monitor", "none", "-qmp", "stdio", "-display", "none",
            "-serial", "file:serial.log", "-cdrom", str(image.resolve()), "-boot", "order=d"]
    if ovmf is not None:
        code = (ovmf / "OVMF_CODE_4M.fd").resolve(strict=True)
        shutil.copyfile(ovmf / "OVMF_VARS_4M.fd", out / "vars.fd")
        args += ["-drive", f"if=pflash,unit=0,format=raw,readonly=on,file={code}",
                 "-drive", "if=pflash,unit=1,format=raw,file=vars.fd"]
    with image.open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    result = {"sha256": digest, "args": args, "stages": [], "passed": False}
    start = time.monotonic()
    with (out / "qemu.log").open("w") as log, subprocess.Popen(
            args, cwd=out, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=log, text=True) as vm:
        try:
            if "QMP" not in json.loads(vm.stdout.readline()):
                raise RuntimeError("Missing monitor greeting")
            qmp(vm, "qmp_capabilities")
            attempts = 0
            for stage in ("locale", "live", "launcher", "files"):
                while time.monotonic() - start < seconds:
                    time.sleep(2)
                    qmp(vm, "screendump", filename="frame.ppm")
                    words = recognize(out / "frame.ppm", out / "frame.png")
                    (out / "last.txt").write_text(words, encoding="utf-8")
                    if (stage == "files" and "no matches" in words.lower() and
                            "search" in words.lower() and attempts < 3):
                        attempts += 1
                        open_files(vm)
                        continue
                    if not detect(stage, words):
                        continue
                    subprocess.run(["convert", out / "frame.ppm", out / f"{stage}.png"],
                                   check=True, timeout=10)
                    result["stages"].append([stage, round(time.monotonic() - start, 1)])
                    print(result["stages"][-1], flush=True)
                    # Only the verified, English default choices on an isolated CD.
                    # No host disks, writable guest disks or network devices attached.
                    if stage in ("locale", "live"):
                        qmp(vm, "send-key", keys=[{"type": "qcode", "data": "ret"}])
                    if stage == "launcher":
                        open_files(vm)
                    break
                else:
                    raise TimeoutError("No guest evidence for " + stage)
            result["passed"] = True
        finally:
            if vm.poll() is None:
                vm.terminate()
                try:
                    vm.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    vm.kill()
                    vm.wait()
            (out / "result.json").write_text(json.dumps(result, indent=2) + "\n")
            (out / "frame.ppm").unlink(missing_ok=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--timeout", type=int, default=360)
    parser.add_argument("--cpu", default="qemu64")
    parser.add_argument("--ovmf", type=Path, help="directory with the x64 OVMF 4M firmware pair")
    options = parser.parse_args()
    test_vm(options.iso, options.out, options.timeout, options.cpu, options.ovmf)
