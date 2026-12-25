"""Disposable QEMU test only. FIFO endpoints must be private to the CI job."""
import os
import struct
from pathlib import Path
import time
import select
def read_exact(fd, size):
    data = bytearray()
    deadline = time.monotonic() + 120
    while len(data) < size:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([fd], [], [], remaining)[0]:
            raise TimeoutError("guest response")
        chunk = os.read(fd, size - len(data))
        if not chunk:
            raise EOFError("guest response")
        data.extend(chunk)
    return data
# O_RDWR prevents FIFO open deadlock; timeout is enforced by the workflow.
rx = os.open("channel.out", os.O_RDWR)
tx = os.open("channel.in", os.O_RDWR)
try:
    # Wait for the guest to configure its serial device before sending bytes.
    deadline = time.monotonic() + 90
    while time.monotonic() < deadline:
        if b"LINWIN_SERIAL_READY" in Path("serial.log").read_bytes():
            break
        time.sleep(0.2)
    else:
        raise TimeoutError("guest serial readiness")
    with os.fdopen(os.dup(tx), "wb") as stream:
        stream.write(Path("request.bin").read_bytes())
    header = read_exact(rx, 4)
    size, = struct.unpack("<I", header)
    if not 21 <= size <= 65536:
        raise ValueError("invalid response size")
    Path("response.bin").write_bytes(header + read_exact(rx, size))
finally:
    os.close(rx)
    os.close(tx)
