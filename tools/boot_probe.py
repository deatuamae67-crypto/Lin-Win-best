"""Require an explicit guest serial marker; timeout alone is not a pass."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import time

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=Path)
    parser.add_argument("--marker", required=True)
    parser.add_argument("--timeout", type=int, default=180)
    parser.add_argument("--log", type=Path, required=True)
    args = parser.parse_args()
    if not args.marker.strip() or args.timeout <= 0:
        parser.error("nonempty marker and positive timeout required")
    with args.iso.open("rb") as image:
        print("ISO SHA256:", hashlib.file_digest(image, "sha256").hexdigest())
    args.log.parent.mkdir(parents=True, exist_ok=True)
    args.log.write_bytes(b"")
    cmd = ["qemu-system-x86_64", "-machine", "pc", "-accel", "tcg",
           "-m", "2048", "-nic", "none", "-display", "none",
           "-monitor", "none", "-no-reboot", "-boot", "d",
           "-cdrom", str(args.iso.resolve()),
           "-serial", "file:" + str(args.log.resolve())]
    marker = args.marker.encode()
    with subprocess.Popen(cmd, stdin=subprocess.DEVNULL) as proc:
        try:
            deadline = time.monotonic() + args.timeout
            while time.monotonic() < deadline:
                if marker in args.log.read_bytes():
                    print("Guest marker observed")
                    return 0
                if proc.poll() is not None:
                    break
                time.sleep(0.5)
            print("Guest marker not observed; boot not verified")
            return 1
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()

if __name__ == "__main__":
    raise SystemExit(main())
