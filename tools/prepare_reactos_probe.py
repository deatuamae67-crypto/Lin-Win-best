"""Modify only a disposable CI checkout, never an upstream repository."""
from pathlib import Path
import sys
root = Path(sys.argv[1]).resolve()
probe = Path(sys.argv[2]).resolve()
assert probe.is_file()
data = root / "boot/bootdata"
assert (data / "bootcdregtest/unattend.inf").is_file()
import shutil
shutil.copyfile(probe, data / "linwin-probe.exe")
(data / "bootcdregtest/regtest.cmd").write_text(
    '@echo off\n"%WINDIR%\\bin\\linwin-probe.exe"\n'
    'if errorlevel 1 (dbgprint LINWIN_NT_PROBE_FAILED) else (dbgprint LINWIN_NT_PROBE_PASSED)\n',
    encoding="ascii")
with (data / "CMakeLists.txt").open("a", encoding="utf-8") as f:
    f.write('\nadd_cd_file(FILE ${CMAKE_CURRENT_SOURCE_DIR}/linwin-probe.exe DESTINATION reactos/bin FOR regtest)\n')
