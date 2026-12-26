import unittest

from tools import installed_media as media

INF = b"""[Directories]
7 = bin
[SourceFiles]
regtest.cmd=7
linwin-probe.exe=7
"""
CMD = br"%SystemRoot%\system32\cmd.exe /c %SystemRoot%\bin\regtest.cmd"
START = b"[GuiRunOnce]\r\n" + CMD + b"\r\n[Display]\r\n"


class InstalledSetupTests(unittest.TestCase):
    def test_exact_section_and_key(self):
        media.verify_setup(INF, START)
        media.verify_setup(INF.upper().replace(b"=7", b" = 7 ; file"), START.lower())

    def test_legacy_or_ambiguous_mappings(self):
        for bad in (INF.replace(b"linwin-probe.exe=7", b""),
                    INF.replace(b"[SourceFiles]", b"[Other]"),
                    INF.replace(b"[Directories]", b"[Other]"),
                    INF.replace(b"7 = bin", b"7 = bin\n7=other"),
                    INF + b"linwin-probe.exe=9\n",
                    INF + b"[SourceFiles]\n", INF + b"REGTEST.CMD = 7\n"):
            with self.assertRaises(ValueError):
                media.verify_setup(bad, START)

    def test_unrelated_or_extra_startup_commands_do_not_pass(self):
        for bad in (START.replace(CMD, b"; " + CMD), START.replace(CMD, b"[Other]\r\n" + CMD),
                    START.replace(CMD, CMD + b"\r\nother.exe"), START + START):
            with self.assertRaises(ValueError):
                media.verify_setup(INF, bad)

    def test_duplicate_and_stale_serial_channels(self):
        job = "12" * 16
        marker = f"LINWIN {job} START".encode()
        disk = b"\n".join(media.markers(job, 0))
        stale = b"\n".join(media.markers("ab" * 16, 0))
        for ports in ([disk, stale], [disk], [disk, b"", b""], [disk, disk]):
            with self.assertRaises(ValueError):
                media.verify_events(job, marker, disk, ports)
