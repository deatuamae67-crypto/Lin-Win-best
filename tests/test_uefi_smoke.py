"""Negative controls use real short-lived pipes without requiring QEMU."""
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from tools import uefi_smoke as smoke


class MonitorTests(unittest.TestCase):
    def play(self, output, timeout=1):
        previous = io.BytesIO(b"INFO executive monitor ready; press ? for commands\n")
        with subprocess.Popen([sys.executable, "-c", output], stdout=subprocess.PIPE,
                              stdin=subprocess.PIPE, bufsize=0) as vm:
            try:
                return smoke.interact(vm, previous, False, timeout)
            finally:
                if vm.poll() is None:
                    vm.kill()
                vm.wait()

    def test_existing_log_is_not_evidence(self):
        with self.assertRaises(EOFError):
            self.play("pass")

    def test_silence_fails(self):
        with self.assertRaises(TimeoutError):
            self.play("import time; time.sleep(10)", 0.1)

    def test_panic_or_reordered_marker_fails(self):
        for line in ("PANIC", "INFO IPC initialized", "ERROR memory map"):
            with self.subTest(line=line), self.assertRaises(RuntimeError):
                self.play(f"print({line!r})")

    def test_missing_memory_and_unexpected_video(self):
        for line, index, headless in [(b"Free pages: 0", 1, False),
                                       (b"GOP: 1x1 stride=1", -1, True),
                                       (b"GOP: 1280x800 stride=1", -1, False),
                                       (b"GOP: 0x0 stride=0", -1, False)]:
            with self.assertRaises(RuntimeError):
                smoke.check_line(line, smoke.DIALOG[index][1], headless)

    def test_stack_registers(self):
        base = 0xffff800000000000
        def reply(root, sp):
            return f"Private CR3: {root} stack entry={sp}"

        smoke.check_stack(reply(1048576, base + 17*4096 - 40))
        for root, sp in [(0, base+4096), (1048577, base+4096),
                         (1048576, base+4095), (1048576, base+17*4096)]:
            with self.assertRaises(RuntimeError):
                smoke.check_stack(reply(root, sp))

    def test_terminal_exception_requires_correct_frame(self):
        base = 0xffff800000000000
        def reply(vector=14, address=base, error=0, task=1, rip=1048576,
                  stack=base+17*4096-88, ist=base+22*4096-176, flags=514):
            return (f"Probe fault vector={vector} code={error} task={task} rip={rip} "
                    f"cr2={address} rsp={stack} ist={ist} flags={flags}").encode()

        smoke.check_exception(reply(), b"g")
        smoke.check_exception(reply(vector=6, address=0), b"u")
        for bad in (reply(vector=6), reply(address=base+1), reply(error=1), reply(task=0),
                    reply(rip=0), reply(stack=base), reply(ist=base+22*4096-168),
                    reply(flags=2), reply()+b" replay", reply().replace(b"Probe", b"ERROR")):
            with self.subTest(bad=bad), self.assertRaises(RuntimeError):
                smoke.check_exception(bad, b"g")
        with self.assertRaises(RuntimeError):
            smoke.check_exception(reply(), b"u")

    def test_ipc_roundtrip_needs_order_identity_and_recovery(self):
        line = (b"IPC CPL3 cycles=16 sender=8 receiver=9 data=PINGPONG "
                b"free=8192/8192")
        smoke.check_ipc(line, 8192)
        for old, new in [(b"8192/8192", b"8192/8191"), (b"PINGPONG", b"PONGPING"),
                         (b"cycles=16", b"cycles=1"), (b"sender=8", b"sender=9"),
                         (b"receiver=9", b"receiver=8")]:
            with self.assertRaises(RuntimeError):
                smoke.check_ipc(line.replace(old, new), 8192)
        with self.assertRaises(RuntimeError):
            smoke.check_ipc(line, 8193)

    def test_user_roundtrip_needs_fault_isolation_and_all_frames_back(self):
        line = (b"User CPL3 write=Ring3 rejected=3 exit=7 fault=14/4 protected=14/5 "
                b"resumed=Ring3 free=4096/4096")
        smoke.check_user(line, 4096)
        for old, new in [(b"4096/4096", b"4096/4095"), (b"14/4", b"14/0"),
                         (b"14/5", b"14/4"), (b"resumed=Ring3", b""),
                         (b"rejected=3", b"rejected=2"), (b"CPL3", b"CPL0")]:
            with self.assertRaises(RuntimeError):
                smoke.check_user(line.replace(old, new), 4096)
        with self.assertRaises(RuntimeError):
            smoke.check_user(line, 4101)

    def test_preemption_needs_two_progressing_workers_and_exact_counts(self):
        line = (b"Preempt irq=10000 slices=4950,5050 progress=89000,90000 "
                b"advances=4948,5049 wake=301 GPR+XMM ok")
        smoke.check_preemption(line)
        for old, new in [(b"irq=10000", b"irq=9999"), (b"4950,5050", b"5000,5000"),
                         (b"89000", b"0"), (b"90000", b"1"), (b"4948", b"2475"),
                         (b"5049", b"5051"), (b"301", b"300"), (b"GPR+XMM", b"GPR")]:
            with self.subTest(old=old), self.assertRaises(RuntimeError):
                smoke.check_preemption(line.replace(old, new))
        with self.assertRaises(RuntimeError):
            smoke.check_preemption(line + b" replay")

    def test_uart_timeout_needs_delivered_ticks(self):
        replies = {"i": "UART TX start=40 end=40 ready",
                   "j": "UART RX start=41 end=44 timeout"}
        smoke.check_clock(replies)
        for key, bad in [("i", "UART TX start=0 end=0 ready"),
                         ("i", "UART TX start=38 end=41 ready"),
                         ("i", "UART TX start=43 end=43 ready"),
                         ("j", "UART RX start=41 end=43 timeout"),
                         ("j", "UART RX start=41 end=44 poll-limit"),
                         ("j", "UART RX start=41 end=41 timeout"),
                         ("j", "UART RX start=41 end=18446744073709551616 timeout")]:
            with self.subTest(bad=bad), self.assertRaises(RuntimeError):
                smoke.check_clock({**replies, key: bad})

    def test_permission_faults_are_bound_to_actual_targets(self):
        base = 0xffff800000000000
        def addresses(code=0x451122, high=base+28*4096, low=0x11c000):
            return f"Protection targets: write={code} high={high} low={low}".encode()

        targets = smoke.check_targets(addresses())
        for invalid in [addresses(0), addresses(low=1), addresses(low=0x451000),
                        addresses(high=base+27*4096), addresses(low=0x11c001)]:
            with self.assertRaises(RuntimeError):
                smoke.check_targets(invalid)
        for command, addr in targets.items():
            code = 3 if command == b"w" else 17
            good = (f"Probe fault vector=14 code={code} task=1 rip={addr} cr2={addr} "
                    f"rsp={base+8192} ist={base+22*4096-176} flags=514")
            smoke.check_exception(good.encode(), command, targets)
            for field, wrong in [(f"code={code}", "code=0"), ("vector=14", "vector=6"),
                                 (f"rip={addr}", "rip=1"), (f"cr2={addr}", "cr2=1")]:
                with self.assertRaises(RuntimeError):
                    smoke.check_exception(good.replace(field, wrong).encode(), command, targets)
            with self.assertRaises(RuntimeError):
                smoke.check_exception(good.encode(), command)
            with self.assertRaises(RuntimeError):
                smoke.check_exception(good.encode(), b"x" if command != b"x" else b"y", targets)

    def test_persistent_frame_round_trip(self):
        replies = {"m": "Free pages: 4097", "b": "Allocated frame: 1048576 free=4096",
                   "f": "Released frame: 1048576 free=4097"}
        smoke.check_frames(replies)
        for key, bad in [("m", "Free pages: 100"),
                         ("b", "Allocated frame: 1048576 free=4097"),
                         ("f", "Released frame: 1048576 free=4096"),
                         ("f", "Released frame: 1052672 free=4097")]:
            with self.assertRaises(RuntimeError):
                smoke.check_frames({**replies, key: bad})
        for address in [0, 4096, 1048577]:
            with self.assertRaises(RuntimeError):
                smoke.check_frames({**replies, "b": f"Allocated frame: {address} free=4096",
                                    "f": f"Released frame: {address} free=4097"})

    def test_heap_must_be_whole_after_boot_log_read(self):
        pattern = dict(smoke.DIALOG)[b"h"]
        for line in (b"Heap: blocks=1 free=16128 largest=16128",
                     b"Heap: blocks=0 free=16384 largest=4096",
                     b"Heap: blocks=0 free=16383 largest=16383"):
            with self.assertRaises(RuntimeError):
                smoke.check_line(line, pattern, False)

    def test_blank_or_short_screen_is_not_keyboard_evidence(self):
        with tempfile.TemporaryDirectory() as root:
            screen = Path(root) / "console.ppm"
            for data in (b"", b"P6\n640 400\n255\n",
                         b"P6\n640 400\n255\n" + bytes(3 * 640 * 400)):
                screen.write_bytes(data)
                with self.assertRaises(RuntimeError):
                    smoke.check_screen(screen, b"Free pages: 52173")

    def test_incomplete_or_extra_digits_cannot_match(self):
        for pages in (None, 5314, 53148, 531470):
            with patch.object(smoke, "screen_pages", return_value=pages):
                with self.assertRaises(RuntimeError):
                    smoke.check_screen(None, b"Free pages: 53147")

    def test_no_blind_boot_or_unobservable_fault(self):
        for headless, fault in ((True, None), (False, b"g")):
            with self.assertRaises(ValueError):
                smoke.boot(None, None, None, None, 256, headless, fault, uart=False)

    def test_optical_catalog_must_reference_the_exact_verified_esp(self):
        with tempfile.TemporaryDirectory() as root:
            esp = Path(root) / "esp.img"
            iso = Path(root) / "monitor.iso"
            esp.write_bytes(b"A" * 2048)
            data = bytearray(21 * 2048)
            boot = 17 * 2048
            cat = 19 * 2048
            marker = b"\0CD001\1EL TORITO SPECIFICATION"
            data[boot:boot+len(marker)] = marker
            data[boot+71] = 19
            data[cat:cat+2] = b"\x01\xef"
            data[cat+28:cat+32] = b"\xaa\x66\x55\xaa"
            data[cat+32] = 0x88
            data[cat+38] = 4
            data[cat+40] = 20
            data[20*2048:] = esp.read_bytes()
            iso.write_bytes(data)
            smoke.check_optical(iso, esp)
            for offset in (boot+1, boot+71, cat+1, cat+28, cat+30, cat+32, cat+33,
                           cat+38, cat+40, cat+43, 20*2048):
                with self.subTest(offset=offset):
                    bad = data.copy()
                    bad[offset] ^= 1
                    iso.write_bytes(bad)
                    with self.assertRaises(ValueError):
                        smoke.check_optical(iso, esp)
            iso.write_bytes(data[:-1])
            with self.assertRaises(ValueError):
                smoke.check_optical(iso, esp)

    def test_disk_must_be_new(self):
        with tempfile.TemporaryDirectory() as root:
            disk = Path(root) / "existing"
            disk.write_bytes(b"keep")
            with self.assertRaises(ValueError):
                smoke.make_disk(disk, disk)
            self.assertEqual(disk.read_bytes(), b"keep")

    def test_other_pe_subsystems_rejected(self):
        data = bytearray(160)
        data[:2] = b"MZ"
        data[60] = 64
        data[64:70] = b"PE\0\0\x64\x86"
        data[88:90] = b"\x0b\x02"
        data[156] = 3
        with self.assertRaises(ValueError):
            smoke.validate_efi(data)
        data[156] = 10
        smoke.validate_efi(data)
