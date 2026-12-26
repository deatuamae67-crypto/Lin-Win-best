from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

from tools import install_vm, installed_media as media, stage_vm_disk as stage

ID = "0123456789abcdef" * 2
START = f"LINWIN {ID} START\r\n".encode()
OK = b"\r\n".join(media.markers(ID, 0)) + b"\r\n"
FAIL = b"\r\n".join(media.markers(ID, 73)) + b"\r\n"


class InstalledTests(unittest.TestCase):
    def test_controlled_failure_cannot_qualify_for_a_disk(self):
        self.assertEqual(media.verify_events(ID, START, FAIL, [b"", FAIL], True), 2)
        with self.assertRaises(ValueError):
            media.verify_events(ID, START, FAIL, [b"", FAIL])
        with self.assertRaises(ValueError):
            media.verify_events(ID, START, OK, [b"", OK], True)

    def test_ports_are_not_merged(self):
        self.assertEqual(media.verify_events(ID, START, OK, [b"log\r\n"+OK, b""]), 1)
        self.assertEqual(media.verify_events(ID, START, OK, [b"", OK]), 2)
        for ports in ([b"", b""], [OK, OK], [OK[:50], OK[50:]], [OK+FAIL, b""],
                      [OK.replace(b"EXIT 0", b"EXIT 1"), b""]):
            with self.assertRaises(ValueError):
                media.verify_events(ID, START, OK, ports)

    def test_stale_wrong_and_partial_evidence(self):
        for run, start, disk in (("0"*32, START, OK), (ID, b"", OK),
                                 (ID, START, OK+OK), (ID, START, OK[:-10])):
            with self.assertRaises(ValueError):
                media.verify_events(run, start, disk, [OK, b""])

    def test_only_a_new_disk_in_an_empty_directory(self):
        with tempfile.TemporaryDirectory() as work:
            here = Path(work)
            disk = here / "disk.raw"
            disk.write_bytes(b"keep")
            with patch.object(media, "verify_media", return_value={}), \
                    patch("subprocess.run") as launch, self.assertRaises(FileExistsError):
                install_vm.install(disk, disk, ID, here)
            launch.assert_not_called()
            self.assertEqual(disk.read_bytes(), b"keep")

    def test_no_cd_after_setup(self):
        setup = install_vm.vm_args(1, Path(__file__))
        boot = install_vm.vm_args(2)
        self.assertIn("-no-reboot", setup)
        self.assertIn("-cdrom", setup)
        self.assertNotIn("-cdrom", boot)
        self.assertEqual(boot.count("-drive"), 1)
        self.assertEqual(boot[boot.index("-nic")+1], "none")
        self.assertEqual(boot[-1], "order=c")
        self.assertEqual(boot.count("-serial"), 2)

    def test_mbr_and_partition_bounds(self):
        with tempfile.TemporaryDirectory() as folder:
            disk = Path(folder)/"disk"
            mbr = bytearray(512)
            mbr[510:] = b"\x55\xaa"
            mbr[450] = 12
            for offset, size in [(0, 1), (1, 0), (1, 2), (1, 1)]:
                struct.pack_into("<II", mbr, 454, offset, size)
                disk.write_bytes(mbr + bytes(512))
                if offset == size == 1:
                    self.assertTrue(media.volume(disk).endswith("@@512"))
                else:
                    with self.assertRaises(ValueError):
                        media.volume(disk)

    def test_reject_unexpected_menu(self):
        menu = b"DefaultOS=ReactOS_Debug\r\n[ReactOS]\r\n[ReactOS_Debug]\r\n"
        self.assertEqual(media.normal_menu(menu), menu.replace(b"_Debug", b"", 1))
        for bad in [b"", menu+menu, menu.replace(b"[ReactOS]", b"")]:
            with self.assertRaises(ValueError):
                media.normal_menu(bad)

    def test_prepare_is_scoped_and_fails_closed(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            data = root/"boot/bootdata"
            reg = data/"bootcdregtest"
            reg.mkdir(parents=True)
            test = root/"app.exe"
            test.write_bytes(b"fixture")
            cmake = data/"CMakeLists.txt"
            cmake.write_text("# test\n")
            (reg/"regtest.cmd").touch()
            (reg/"unattend.inf").write_bytes(br'%SystemRoot%\system32\cmd.exe /c "regtest.cmd"')
            (data/"txtsetup.sif").write_bytes(b'SetupDebugOptions = "/DEBUG /KDSERIAL /DEBUGPORT=COM1 /FIRSTCHANCE"')
            with self.assertRaises(ValueError):
                stage.prepare(root, test, ID + "&")
            self.assertFalse((data/stage.PROBE).exists())
            stage.prepare(root, test, ID)
            self.assertIn("FOR bootcd regtest", cmake.read_text())
            self.assertEqual((reg/"regtest.cmd").read_bytes(), stage.script(ID))
            self.assertIn(b"--negative", stage.script(ID, True))
            with self.assertRaises(ValueError):
                stage.prepare(root, test, ID)

    def test_diagnose_stopped_vm_independently_of_serial(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            ports = [folder / "one.log", folder / "two.log"]
            for port in ports:
                port.write_bytes(b"")
            for contents, diagnosis in [
                    ([b""], "missing-or-stale-runonce"),
                    ([START, b""], "missing-or-stale-probe"),
                    ([START, OK.splitlines()[0]], "incomplete-probe"),
                    ([START, FAIL], "unexpected-application-result"),
                    ([START, OK], "serial-transport")]:
                with (patch.object(media, "read_disk", side_effect=contents),
                      patch.object(media, "volume", return_value="fat")):
                    self.assertEqual(install_vm.diagnose("disk", ID, ports, False), diagnosis)
            ports[0].write_bytes(OK)
            with (patch.object(media, "read_disk", side_effect=[START, OK]),
                  patch.object(media, "volume", return_value="fat")):
                self.assertEqual(install_vm.diagnose("disk", ID, ports, False),
                                 "guest-output-present-check-vm-and-installed-bytes")
