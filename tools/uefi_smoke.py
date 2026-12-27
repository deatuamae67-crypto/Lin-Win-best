"""Build disposable FAT media and exercise the independent x64 monitor under OVMF."""
import argparse
from contextlib import ExitStack, contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import shutil
import socket
import subprocess
import tempfile
import time

START = (
    rb"INFO Lin-Win: ExitBootServices complete",
    rb"INFO ACPI 2 RSDP validated",
    rb"INFO memory map descriptors: [1-9][0-9]*",
    rb"INFO PMM metadata initialized",
    rb"INFO private CR3 and guarded NX stack active",
    rb"INFO supervisor W\^X and CR0.WP active",
    rb"INFO GDT TSS and exception gates active",
    rb"INFO PIT IRQ0 active at 100 Hz",
    rb"INFO RAM filesystem initialized",
    rb"INFO scheduler selection initialized",
    rb"INFO IPC initialized",
    rb"INFO heap fragmented free=8192 largest=4096 restored=16384 \(h for heap stats\)",
    rb"INFO executive monitor ready; press \? for commands",
)
TARGETS = rb"Protection targets: write=([0-9]+) high=([0-9]+) low=([0-9]+)"
USER_RESULT = (rb"User CPL3 write=Ring3 rejected=3 exit=7 fault=14/4 protected=14/5 "
               rb"resumed=Ring3 free=([0-9]+)/([0-9]+)")
IPC_RESULT = (rb"IPC CPL3 cycles=16 sender=8 receiver=9 data=PINGPONG "
              rb"free=([0-9]+)/([0-9]+)")
DIALOG = (
    (b"?", rb"\? help \| m memory \| l boot log \| s scheduler .*q halt"),
    (b"m", rb"Free pages: [1-9][0-9]*"),
    (b"l", rb"Lin-Win executive online"),
    (b"h", rb"Heap: blocks=0 free=16384 largest=16384"),
    (b"s", rb"Selected thread: 1"),
    (b"a", rb"ACPI XSDT: [1-9][0-9]*"),
    (b"r", rb"Private CR3: [0-9]+ stack entry=[0-9]+"),
    (b"b", rb"Allocated frame: [1-9][0-9]* free=[0-9]+"),
    (b"f", rb"Released frame: [1-9][0-9]* free=[1-9][0-9]*"),
    (b"i", rb"UART TX start=([0-9]+) end=([0-9]+) ready"),
    (b"j", rb"UART RX start=([0-9]+) end=([0-9]+) timeout"),
    (b"t", TARGETS),
    (b"z", USER_RESULT),
    (b"n", IPC_RESULT),
    (b"v", rb"GOP: ([0-9]+)x([0-9]+) stride=([0-9]+)"),
)


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def validate_efi(data):
    offset = int.from_bytes(data[60:64], "little")
    if (data[:2] != b"MZ" or not 64 <= offset <= len(data) - 96 or
            data[offset:offset+6] != b"PE\0\0\x64\x86" or
            data[offset+24:offset+26] != b"\x0b\x02" or
            data[offset+92:offset+94] != b"\x0a\0"):
        raise ValueError("Expected an AMD64 PE32+ EFI application")


# Stable FAT and ISO metadata for equal inputs on the same toolchain.
MEDIA_ENV = dict(os.environ, SOURCE_DATE_EPOCH="1577836800", TZ="UTC")


def make_disk(efi, disk, *, optical=False):
    validate_efi(efi.read_bytes())
    # El Torito stores the sector count in a 16-bit field, in 512-byte units.
    # Exclusive create prevents accidental formatting of existing paths.
    with disk.open("xb") as f:
        f.truncate((8 if optical else 32) * 1024**2)
    subprocess.run(["mkfs.vfat", "--invariant", "-n", "LINWIN", disk],
                   check=True, env=MEDIA_ENV)
    subprocess.run(["mmd", "-i", disk, "::EFI", "::EFI/BOOT"], check=True, env=MEDIA_ENV)
    target = "::EFI/BOOT/BOOTX64.EFI"
    subprocess.run(["mcopy", "-i", disk, efi, target], check=True, env=MEDIA_ENV)
    if subprocess.check_output(["mtype", "-i", disk, target]) != efi.read_bytes():
        raise ValueError("EFI payload changed during FAT copy")


def check_optical(image, esp):
    """Check our single-entry UEFI catalog and its referenced FAT image."""
    block = 2048
    with image.open("rb") as f:
        f.seek(17 * block)
        record = f.read(block)
        if len(record) != block or not record.startswith(b"\0CD001\1EL TORITO SPECIFICATION"):
            raise ValueError("Missing El Torito boot record")
        catalog = int.from_bytes(record[71:75], "little")
        f.seek(catalog * block)
        entry = f.read(64)
        if (len(entry) != 64 or entry[:2] != b"\x01\xef" or entry[30:32] != b"\x55\xaa"
                or sum(int.from_bytes(entry[i:i+2], "little") for i in range(0, 32, 2)) & 0xffff
                or entry[32:34] != b"\x88\0"):
            raise ValueError("Invalid UEFI boot catalog")
        size = int.from_bytes(entry[38:40], "little") * 512
        start = int.from_bytes(entry[40:44], "little") * block
        if not size or size != esp.stat().st_size or start + size > image.stat().st_size:
            raise ValueError("Invalid optical boot extent")
        f.seek(start)
        if f.read(size) != esp.read_bytes():
            raise ValueError("Embedded boot image differs from the verified FAT image")


def make_iso(efi, image):
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        esp = root / "esp.img"
        make_disk(efi, esp, optical=True)
        loader = root / "EFI" / "BOOT" / "BOOTX64.EFI"
        loader.parent.mkdir(parents=True)
        shutil.copyfile(efi, loader)
        with image.open("xb") as f:
            subprocess.run(["xorriso", "-as", "mkisofs", "-quiet", "-V", "LINWIN_X64",
                            "-uid", "0", "-gid", "0", "-dir-mode", "0555", "-file-mode", "0444",
                            "--modification-date=2020010100000000",
                            "--set_all_file_dates", "2020010100000000",
                            "-e", esp.name, "-no-emul-boot", "-o", "-", root],
                           stdout=f, check=True, env=MEDIA_ENV)
        check_optical(image, esp)


def check_line(line, pattern, headless):
    if b"PANIC" in line or b"ERROR" in line:
        raise RuntimeError(f"Guest error: {line!r}")
    match = re.fullmatch(pattern, line)
    if not match:
        raise RuntimeError(f"Expected {pattern!r}, received {line!r}")
    if pattern == DIALOG[-1][1]:
        width, height, stride = map(int, match.groups())
        if headless:
            if (width, height, stride) != (0, 0, 0):
                raise RuntimeError("Unexpected video device")
        elif not (0 < width <= stride and height > 0):
            raise RuntimeError("Invalid GOP mode")


def check_stack(reply):
    root, sp = map(int, re.findall(r"[0-9]+", reply.split(": ", 1)[1]))
    base = 0xffff800000000000
    if not (1024**2 <= root < 1 << 47 and root % 4096 == 0 and
            base + 4096 <= sp < base + 17 * 4096):
        raise RuntimeError("Kernel stack or page table register outside reserved range")


def check_ipc(line, free):
    match = re.fullmatch(IPC_RESULT, line)
    if not match or free < 5 or tuple(map(int, match.groups())) != (free, free):
        raise RuntimeError("Incorrect process message exchange or frame leak")


def check_user(line, free):
    match = re.fullmatch(USER_RESULT, line)
    if not match or free < 5 or tuple(map(int, match.groups())) != (free, free):
        raise RuntimeError("Missing user execution, fault isolation or page reclamation")


def check_preemption(line):
    m = re.fullmatch(rb"Preempt irq=10000 slices=4950,5050 progress=([0-9]+),([0-9]+) "
                     rb"advances=([0-9]+),([0-9]+) wake=301 GPR\+XMM ok", line)
    if not m:
        raise RuntimeError(f"Missing IRQ preemption evidence: {line[:240]!r}")
    a, b, na, nb = map(int, m.groups())
    for count, advances, total in ((a, na, 4950), (b, nb, 5050)):
        if not (total // 2 < advances <= total and advances <= count < 1 << 64):
            raise RuntimeError("Insufficient independent task progress")


def check_clock(replies):
    # Send no other input while the guest samples RX. A spin budget being
    # exhausted without any IRQs is a separate failure, never a clock tick.
    def sample(key):
        pattern = dict(DIALOG)[key.encode()]
        match = re.fullmatch(pattern, replies[key].encode())
        if not match:
            raise RuntimeError("Missing or incorrect UART deadline result")
        return tuple(map(int, match.groups()))

    tx, sent = sample("i")
    rx, expired = sample("j")
    if not (3 <= tx <= sent <= rx < expired < 1 << 64
            and sent - tx < 3 and expired - rx >= 3):
        raise RuntimeError("Non-monotonic interrupt counter or early timeout")


def check_targets(reply):
    match = re.fullmatch(TARGETS, reply)
    if not match:
        raise RuntimeError("Missing permission probe addresses")
    code, high, low = map(int, match.groups())
    if not (0 < code < 1 << 47 and high == 0xffff800000000000 + 28 * 4096
            and 1024**2 <= low < 1 << 47 and low % 4096 == 0
            and code // 4096 != low // 4096):
        raise RuntimeError("Invalid permission probe addresses")
    return {b"w": code, b"x": high, b"y": low}


def check_exception(reply, command, targets=None):
    m = re.fullmatch(rb"Probe fault vector=([0-9]+) code=([0-9]+) task=1 rip=([0-9]+) "
                     rb"cr2=([0-9]+) rsp=([0-9]+) ist=([0-9]+) flags=([0-9]+)", reply)
    if not m or command not in (b"g", b"u", b"w", b"x", b"y"):
        raise RuntimeError("Missing or unexpected processor exception")
    vector, code, rip, cr2, rsp, ist, flags = map(int, m.groups())
    base = 0xffff800000000000
    if (vector != (6 if command == b"u" else 14)
            or not base + 4096 <= rsp < base + 17 * 4096
            or ist != base + 22 * 4096 - 22 * 8
            or flags & 0x202 != 0x202):
        raise RuntimeError("Incorrect exception vector, flags or saved context")
    if command in (b"g", b"u"):
        # CR2 is unspecified for invalid opcodes.
        if code or not 0 < rip < 1 << 47 or (command == b"g" and cr2 != base):
            raise RuntimeError("Incorrect guard or opcode fault")
    elif (code != (3 if command == b"w" else 17)
          or not targets or targets.get(command) != cr2 or rip != cr2):
        raise RuntimeError("Protection fault at wrong instruction or address")


def check_frames(replies):
    total = int(replies["m"].split()[-1])
    addr, remaining = map(int, re.findall(r"[0-9]+", replies["b"]))
    returned, restored = map(int, re.findall(r"[0-9]+", replies["f"]))
    if (addr < 1024**2 or addr % 4096 or returned != addr or
            remaining + 1 != total or restored != total):
        raise RuntimeError("Physical frame accounting mismatch")


def screen_pages(path):
    # QEMU writes a binary PPM. Require the accent bar, prompt and actual
    # glyphs in the output region, not just a successful QMP command.
    with path.open("rb") as f:
        if f.readline(16).strip() != b"P6":
            raise RuntimeError("Unknown screendump format")
        width, height = map(int, f.readline(48).split())
        if not (640 <= width <= 4096 and 400 <= height <= 2160
                and f.readline(16).strip() == b"255"):
            raise RuntimeError("Bad screendump dimensions")
        data = f.read(3 * width * height + 1)
    if len(data) != 3 * width * height:
        raise RuntimeError("Incomplete screendump")
    scale = 3 if width >= 1920 and height >= 1000 else (
        2 if width >= 960 and height >= 600 else 1)
    def sample(x, y):
        pos = (width * y + x) * 3
        return data[pos:pos+3]

    if (sample(0, 0) != bytes.fromhex("408aff")
            or sample(12*scale, height-15*scale) != bytes.fromhex("5de4cd")):
        raise RuntimeError("Missing console header or prompt")

    # Read the 5x7 glyphs independently of the guest. The output row can
    # move when a narrower display wraps an earlier message.
    font = {
        "F": (31,16,16,30,16,16,16), "R": (30,17,17,30,20,18,17),
        "E": (31,16,16,30,16,16,31), "P": (30,17,17,30,16,16,16),
        "A": (14,17,17,31,17,17,17), "G": (14,17,16,23,17,17,14),
        "S": (15,16,16,14,1,1,30), ":": (0,4,4,0,4,4,0),
        " ": (0,)*7, "0": (14,17,19,21,25,17,14),
        "1": (4,12,4,4,4,4,14), "2": (14,17,1,2,4,8,31),
        "3": (30,1,1,14,1,1,30), "4": (2,6,10,18,31,2,2),
        "5": (31,16,16,30,1,1,30), "6": (14,16,16,30,17,17,14),
        "7": (31,1,2,4,8,8,8), "8": (14,17,17,14,17,17,14),
        "9": (14,17,17,15,1,1,14),
    }
    ink, bg = bytes.fromhex("e3ecfd"), bytes.fromhex("0b1322")
    letters = {bits: letter for letter, bits in font.items()}

    def letter_at(top, index):
        rows = []
        for dy in range(7):
            bits = 0
            for dx in range(5):
                x = (12 + index*6 + dx) * scale
                color = sample(x, (top+dy)*scale)
                if color not in (ink, bg):
                    return "?"
                bits = (bits << 1) | (color == ink)
            rows.append(bits)
        return letters.get(tuple(rows), "?")

    for row in range(min(52, (height//scale-74)//11)):
        top = 46 + row*11
        if letter_at(top, 0) != "F":
            continue
        line = "".join(letter_at(top, i) for i in range(32))
        match = re.fullmatch(r"FREE PAGES: ([1-9][0-9]*) +", line)
        if match:
            return int(match[1])
    return None


def check_screen(path, memory):
    check_line(memory, dict(DIALOG)[b"m"], False)
    if screen_pages(path) != int(memory.split()[-1]):
        raise RuntimeError("Visible free page count does not match the serial reply")


@contextmanager
def qmp(sock):
    with sock:
        sock.settimeout(5)
        with sock.makefile("rb") as feed:
            def receive():
                raw = feed.readline(65537)
                if not raw or len(raw) > 65536:
                    raise RuntimeError("Invalid QMP reply")
                return json.loads(raw)

            def command(name, **args):
                packet = {"execute": name, "arguments": args, "id": name}
                sock.sendall(json.dumps(packet).encode() + b"\n")
                for _ in range(64):
                    reply = receive()
                    if "event" in reply:
                        continue
                    if reply.get("id") != name or "return" not in reply:
                        raise RuntimeError(f"QMP rejected {name}: {reply}")
                    return
                raise RuntimeError("QMP event limit")

            if "QMP" not in receive():
                raise RuntimeError("Missing QMP greeting")
            command("qmp_capabilities")
            yield command


def keyboard_only(sock, path, ram):
    """Prove MEM, CLEAR, MEM via pixels alone with the emulated UART absent."""
    deadline = time.monotonic() + 60
    with qmp(sock) as command:
        def wait_screen(filled):
            while time.monotonic() < deadline:
                command("screendump", filename=str(path.resolve()))
                try:
                    pages = screen_pages(path)
                except (RuntimeError, ValueError):
                    # Firmware splash, mode switch or partially drawn prompt.
                    pass
                else:
                    if filled == (pages is not None):
                        return pages
                time.sleep(0.15)
            raise TimeoutError("No matching display response from the keyboard-only guest")

        def submit(word):
            events = [{"type": "key", "data": {"down": down,
                       "key": {"type": "qcode", "data": key}}}
                      for key in (*word, "ret") for down in (True, False)]
            command("input-send-event", events=events)

        wait_screen(False)
        submit("mem")
        pages = wait_screen(True)
        if pages >= ram * 256:
            raise RuntimeError("More free pages than available RAM")
        first = digest(path)
        path.rename(path.with_name("first.ppm"))
        submit("clear")
        wait_screen(False)
        path.rename(path.with_name("cleared.ppm"))
        submit("mem")
        if wait_screen(True) != pages:
            raise RuntimeError("Free page count changed after CLEAR")
        return {"free_pages": pages, "first_sha256": first,
                "cleared_sha256": digest(path.with_name("cleared.ppm")),
                "screen_sha256": digest(path)}


def test_keyboard(sock, path, read_line, vm):
    with qmp(sock) as command:
        # Hold M for two make codes. Backspace removes the repeat, then
        # E M and Enter must dispatch MEM. No serial command is sent here.
        strokes = [("m", True), ("m", True), ("m", False)]
        strokes += [(key, down) for key in ("backspace", "e", "m", "ret")
                    for down in (True, False)]
        events = [{"type": "key", "data": {"down": down,
                   "key": {"type": "qcode", "data": key}}} for key, down in strokes]
        command("input-send-event", events=events)
        memory = read_line()
        check_line(memory, dict(DIALOG)[b"m"], False)
        vm.stdin.write(b"o")
        vm.stdin.flush()
        counts = read_line()
        if counts != b"PS2 down=5 up=5 repeat=1 lost=0":
            raise RuntimeError(f"Unexpected keyboard evidence: {counts!r}")
        command("screendump", filename=str(path.resolve()))
        check_screen(path, memory)
        return {"keyboard_memory": memory.decode(), "keys": counts.decode(),
                "screen_sha256": digest(path)}


def interact(vm, serial, headless, timeout=90, *, fault=b"g", console=None):
    # Read a fresh pipe, never a saved log. Do not send the next command
    # until the previous command has produced its complete response.
    pending = bytearray()
    deadline = time.monotonic() + timeout
    total = 0
    with selectors.DefaultSelector() as selector:
        selector.register(vm.stdout, selectors.EVENT_READ)

        def read_line():
            nonlocal total
            while b"\n" not in pending:
                remaining = deadline - time.monotonic()
                if remaining <= 0 or not selector.select(remaining):
                    raise TimeoutError("Monitor timed out")
                data = os.read(vm.stdout.fileno(), 4096)
                if not data:
                    raise EOFError("Guest stopped before completing the dialogue")
                serial.write(data)
                serial.flush()
                total += len(data)
                if total > 1024**2:
                    raise RuntimeError("Serial log limit exceeded")
                pending.extend(data)
            n = pending.index(b"\n")
            line = bytes(pending[:n]).rstrip(b"\r")
            del pending[:n+1]
            return line

        while True:
            line = read_line()
            if b"PANIC" in line or b"ERROR" in line or line.startswith(b"INFO "):
                check_line(line, START[0], headless)
                break
        for pattern in START[1:]:
            check_line(read_line(), pattern, headless)
        replies = {}
        if console:
            if pending or selector.select(0):
                raise RuntimeError("Unsolicited output before keyboard test")
            replies.update(test_keyboard(*console, read_line, vm))
        for command, pattern in DIALOG:
            if pending or selector.select(0):
                raise RuntimeError("Unsolicited monitor output")
            vm.stdin.write(command)
            vm.stdin.flush()
            reply = read_line()
            check_line(reply, pattern, headless)
            replies[command.decode()] = reply.decode()
        free = int(replies["m"].split()[-1])
        check_user(replies["z"].encode(), free)
        check_ipc(replies["n"].encode(), free)
        if fault == b"u":
            # Use one headless boot for the extended test. Prove we returned
            # to the same monitor and can still select the initial task.
            for key in (b"k", b"s", b"z", b"n"):
                if pending or selector.select(0):
                    raise RuntimeError("Unsolicited context-switch response")
                vm.stdin.write(key)
                vm.stdin.flush()
                line = read_line()
                if key == b"k":
                    check_preemption(line)
                    replies["k"] = line.decode()
                elif key == b"z":
                    check_user(line, free)
                    replies["user_after_preemption"] = line.decode()
                elif key == b"n":
                    check_ipc(line, free)
                    replies["ipc_after_preemption"] = line.decode()
                else:
                    check_line(line, dict(DIALOG)[b"s"], headless)
                    replies["after_preemption"] = line.decode()
        if console and replies["keyboard_memory"] != replies["m"]:
            raise RuntimeError("Keyboard and serial memory replies disagree")
        check_stack(replies["r"])
        check_clock(replies)
        check_frames(replies)
        if pending or selector.select(0):
            raise RuntimeError("Unsolicited output before fault probe")
        targets = check_targets(replies["t"].encode())
        command = fault
        vm.stdin.write(command)
        vm.stdin.flush()
        reply = read_line()
        check_exception(reply, command, targets)
        replies[command.decode()] = reply.decode()
        if pending or selector.select(0.2) or vm.poll() is not None:
            raise RuntimeError("Unexpected output or exit after final reply")
        return replies


def boot(disk, code, seed, out, ram, headless, fault, *, optical=False, uart=True):
    if not uart and (headless or fault is not None):
        raise ValueError("A keyboard-only guest requires VGA and no serial fault command")
    out.mkdir()
    with tempfile.TemporaryDirectory() as temp, ExitStack() as cleanup:
        nvram = Path(temp) / "vars.fd"
        shutil.copyfile(seed, nvram)
        args = ["qemu-system-x86_64", "-machine", "q35", "-accel", "tcg",
                "-m", str(ram), "-smp", "1", "-nodefaults", "-nic", "none",
                "-no-reboot", "-display", "none", "-monitor", "none",
                "-serial", "stdio" if uart else "none",
                "-drive", f"if=pflash,unit=0,format=raw,readonly=on,file={code}",
                "-drive", f"if=pflash,unit=1,format=raw,file={nvram}"]
        if optical:
            # Attach only a read-only CD. No fallback disk or network boot.
            args += ["-drive", f"if=none,id=lwcd,media=cdrom,format=raw,readonly=on,file={disk}",
                     "-device", "ide-cd,drive=lwcd,bootindex=1", "-boot", "strict=on"]
        else:
            args += ["-drive", f"if=virtio,format=raw,snapshot=on,file={disk}"]
        console = None
        inherited = ()
        if not headless:
            args += ["-device", "VGA"]
            if not uart or fault == b"g":
                # Use a private, already connected pair. No listening socket,
                # filesystem path or network access is required.
                control, guest = socket.socketpair()
                cleanup.callback(control.close)
                cleanup.callback(guest.close)
                inherited = (guest.fileno(),)
                args += ["-chardev", f"socket,id=control,fd={guest.fileno()}",
                         "-mon", "chardev=control,mode=control"]
                console = (control, out / "console.ppm")
        if os.environ.get("QEMU_BIOS_DIR"):
            args += ["-L", os.environ["QEMU_BIOS_DIR"]]
        with (out / "qemu.stderr").open("xb") as err, (out / "serial.log").open("xb") as log:
            with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=err, bufsize=0, pass_fds=inherited) as vm:
                if console:
                    guest.close()
                try:
                    if uart:
                        replies = interact(vm, log, headless, fault=fault, console=console)
                    else:
                        replies = keyboard_only(*console, ram)
                        if vm.poll() is not None:
                            raise RuntimeError("Keyboard-only guest exited")
                finally:
                    if vm.poll() is None:
                        vm.terminate()
                        try:
                            vm.wait(timeout=5)
                        except subprocess.TimeoutExpired:
                            vm.kill()
                            vm.wait()
    return {"ram_mib": ram, "video": not headless, "uart": uart, "responses": replies,
            "serial_sha256": digest(out / "serial.log") if uart else None}


def test_optical(args, report):
    name = "linwin-executive-x64.iso"
    with tempfile.TemporaryDirectory() as temp:
        image = Path(temp) / name
        make_iso(args.efi, image)
        before = digest(image)
        results = []
        report["optical"] = {"sha256": before, "boots": results}
        for ram, headless, fault in [(256, False, b"g"), (512, True, b"w")]:
            out = args.out / ("cd-serial" if headless else "cd-video")
            results.append(boot(image, args.code, args.vars, out, ram, headless,
                                fault, optical=True))
        results.append(boot(image, args.code, args.vars, args.out / "cd-keyboard",
                            256, False, None, optical=True, uart=False))
        if digest(image) != before or digest(args.efi) != report["efi_sha256"]:
            raise RuntimeError("ISO or EFI changed during boot tests")
        # Only the tested bytes go in the result directory.
        output = args.out / name
        with image.open("rb") as src, output.open("xb") as dst:
            shutil.copyfileobj(src, dst)
        if digest(output) != before:
            raise RuntimeError("Exported ISO changed")
        with (args.out / (name + ".sha256")).open("x") as f:
            f.write(f"{before}  {name}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("efi", type=Path)
    parser.add_argument("out", type=Path, help="New directory for all results")
    parser.add_argument("--code", type=Path, default="/usr/share/OVMF/OVMF_CODE_4M.fd")
    parser.add_argument("--vars", type=Path, default="/usr/share/OVMF/OVMF_VARS_4M.fd")
    parser.add_argument("--iso", action="store_true", help="Build and boot a UEFI CD with xorriso")
    args = parser.parse_args()
    args.out.mkdir(parents=True)
    disk = args.out / "linwin-x64.img"
    make_disk(args.efi, disk)
    report = {"passed": False, "efi_sha256": digest(args.efi), "image_sha256": digest(disk),
              "code_sha256": digest(args.code), "vars_sha256": digest(args.vars),
              "qemu": subprocess.check_output(["qemu-system-x86_64", "-version"],
                                               text=True).splitlines()[0],
              "machine": "q35/tcg", "vcpus": 1, "boots": []}
    try:
        cases = [(256, False, b"g"), (512, True, b"u"), (1024, False, b"g"),
                 (256, True, b"w"), (512, False, b"x"), (512, False, b"y")]
        for i, (ram, headless, fault) in enumerate(cases, 1):
            evidence = boot(disk, args.code, args.vars, args.out / f"boot-{i}",
                            ram, headless, fault)
            report["boots"].append(evidence)
            print(evidence, flush=True)
        if digest(disk) != report["image_sha256"]:
            raise RuntimeError("Boot image changed")
        if args.iso:
            test_optical(args, report)
        report["passed"] = True
    finally:
        (args.out / "report.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
