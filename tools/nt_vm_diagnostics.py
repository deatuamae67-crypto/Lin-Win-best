"""Collect bounded QMP events, display and serial evidence from a disposable NT VM."""
import subprocess,time,socket,json,sys
from pathlib import Path
out=Path("diagnostics")
out.mkdir(exist_ok=True)
subprocess.run(["qemu-img","create","-f","qcow2","guest.qcow2","8G"],check=True)
passed=False
events=[]
def exchange(f,cmd,args=None):
    f.write((json.dumps({"execute":cmd,"arguments":args or {}})+"\n").encode())
    f.flush()
    while True:
        line=f.readline()
        if not line:raise EOFError("QMP disconnected")
        obj=json.loads(line)
        if "event" in obj:events.append(obj)
        elif "error" in obj:raise RuntimeError(str(obj["error"]))
        elif "return" in obj:return obj["return"]
with open(out/"qemu.stderr","wb") as err:
    vm=subprocess.Popen(["qemu-system-x86_64","-accel","tcg","-m","2048","-smp",sys.argv[2] if len(sys.argv)>2 else "1","-nic","none","-display","none","-qmp","unix:nt-qmp.sock,server=on,wait=off","-serial","file:diagnostics/serial.log","-drive","file=guest.qcow2,format=qcow2","-cdrom",sys.argv[1],"-boot","order=c,once=d"],stdout=subprocess.DEVNULL,stderr=err)
    try:
        for _ in range(100):
            if Path("nt-qmp.sock").exists():break
            if vm.poll() is not None:raise RuntimeError("QEMU exited")
            time.sleep(.1)
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(10)
            s.connect("nt-qmp.sock")
            with s.makefile("rwb") as f:
                json.loads(f.readline())
                exchange(f,"qmp_capabilities")
                for i in range(72):
                    time.sleep(15)
                    if vm.poll() is not None:break
                    status=exchange(f,"query-status")
                    events.append({"sample":i,"status":status})
                    exchange(f,"screendump",{"filename":str((out/f"screen-{i:02}.ppm").resolve())})
                    log=out/"serial.log"
                    if log.exists():
                        with log.open("rb") as stream:
                            stream.seek(max(0,log.stat().st_size-1048576))
                            tail=stream.read()
                        if b"LINWIN_NT_PROBE_FAILED" in tail:break
                        if b"LINWIN_NT_PROBE_PASSED" in tail:
                            passed=True
                            break
                    if status.get("status") in ("internal-error","guest-panicked","shutdown"):break
    finally:
        (out/"events.json").write_text(json.dumps(events,indent=2))
        (out/"result.json").write_text(json.dumps({"probe_passed":passed,"scope":"installed guest behavior probe","qemu_exit":vm.poll()}))
        if vm.poll() is None:
            vm.terminate()
            try:vm.wait(timeout=10)
            except subprocess.TimeoutExpired:vm.kill();vm.wait()
sys.exit(0 if passed else 1)
