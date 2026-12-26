import tempfile
import unittest
from pathlib import Path
from tools import live_desktop as live
from tools.smoke_live_desktop import detect

MENU = (b"[FREELOADER]\r\nDefaultOS=LiveImg_Debug\r\nTimeOut=10\r\n"
        b"[Setup]\r\nBootType=ReactOSSetup\r\n[LiveImg]\r\n"
        b"BootType=Windows2003\r\nOptions=/FASTDETECT /MININT\r\n"
        b"[LiveImg_Debug]\r\nOptions=/DEBUG\r\n")


class DesktopTests(unittest.TestCase):
    def test_graphical_default_preserves_setup_and_debug(self):
        for source in [MENU, MENU.replace(b"\r\n", b"\n")]:
            result = live.boot_menu(source)
            self.assertIn(b"DefaultOS=LiveImg\r\n", result)
            self.assertIn(b"TimeOut=3\r\n", result)
            self.assertEqual(MENU.split(b"[Setup]")[1], result.split(b"[Setup]")[1])

    def test_bad_menu(self):
        for bad in [MENU * 2, MENU.replace(b"/MININT", b"/DEBUG"), b""]:
            with self.assertRaises(ValueError):
                live.boot_menu(bad)

    def test_input_hash_checked_before_packaging(self):
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder) / "base.iso"
            base.write_bytes(b"not an iso")
            with self.assertRaises(ValueError):
                live.build_image(base, base.parent / "output", "x86", live.BASES["x86"])
            self.assertFalse((base.parent / "output").exists())

    def test_all_native_targets_present(self):
        sources = {f.stem.replace("_", "-") for f in (live.ROOT / "native").glob("*.c")}
        self.assertEqual(set(live.PROGRAMS), sources)
        self.assertIn(b"%SystemDrive%\\extras\\linwin\\desktop-launcher.exe", live.START)

    def test_desktop_requires_each_stage(self):
        self.assertFalse(detect("live", "Install ReactOS"))
        self.assertFalse(detect("launcher", "ReactOS Desktop"))
        self.assertFalse(detect("files", "Lin-Win Files"))
        self.assertTrue(detect("locale", "Keyboard layout: US\nNext"))
        self.assertTrue(detect("live", "Run ReactOS Live CD\nInstall ReactOS"))
        self.assertTrue(detect("launcher", "Files Settings Processes Network"))
        self.assertTrue(detect("files", "New folder Rename Paste Properties"))

    def test_desktop_entries(self):
        import re
        source = (live.ROOT / "native/desktop_launcher.c").read_text(encoding="utf-8")
        local = re.findall(r'^    TILE\("([^"]+)"', source, re.MULTILINE)
        system = re.findall(r'^    SYSTEM_TILE\("([^"]+)"', source, re.MULTILINE)
        self.assertCountEqual(local, set(live.GUI) - {"desktop-launcher"})
        self.assertCountEqual(system, ["notepad", "calc", "mspaint"])
