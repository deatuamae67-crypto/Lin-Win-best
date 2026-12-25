"""Collect serial and display evidence from a disposable NT installation."""
import subprocess, time, socket, json, sys
from pathlib import Path
out=Path("diagnostics")
out.mkdir(exist_ok=True)
subprocess.run(["qemu-img","create","-f","qcow2","guest.qcow2","8G"],check=True)
vm=subprocess.Popen(["qemu-system-x86_64","-accel","tcg","-m","2048","-smp","2","-nic","none","-display","none","-monitor","unix:nt-monitor.sock,server=on,wait=off","-serial","file:diagnostics/serial.log","-drive","file=guest.qcow2,format=qcow2","-cdrom",sys.argv[1],"-boot","order=c,once=d"],stdout=subprocess.DEVNULL,stderr=open(out/"qemu.stderr","wb"))
passed=False
try:
    for i in range(24):
        time.sleep(45)
        log=(out/"serial.log").read_bytes() if (out/"serial.log").exists() else b""
        try:
            with socket.socket(socket.AF_UNIX) as s:
                s.settimeout(3)
                s.connect("nt-monitor.sock")
                s.sendall(f"screendump diagnostics/screen-{i:02}.ppm\n".encode())
                time.sleep(1)
        except OSError as e:
            print("monitor:",e)
        if b"LINWIN_NT_PROBE_FAILED" in log: break
        if b"LINWIN_NT_PROBE_PASSED" in log:
            passed=True
            break
        if vm.poll() is not None: break
    (out/"result.json").write_text(json.dumps({"probe_passed":passed,"scope":"installed guest behavior probe"}))
    print(log[-16000:].decode(errors="replace"))
finally:
    if vm.poll() is None:
        vm.terminate()
        try: vm.wait(timeout=10)
        except subprocess.TimeoutExpired: vm.kill(); vm.wait()
sys.exit(0 if passed else 1)
