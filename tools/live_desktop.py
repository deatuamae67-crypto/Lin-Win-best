"""Build the native desktop and add it to a Lin-Win ReactOS BootCD copy."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

if __package__:
    from .pe_security_gate import inspect
else:
    from pe_security_gate import inspect

ROOT = Path(__file__).resolve().parents[1]
# Private build inputs from the two pinned ReactOS baselines (GitHub Actions).
BASES = {
    "x86": "7c1a0e04ea65a0ea0813030b2ba16b98f7a3bb7bd157ab7985af567422b4351a",
    "x64": "ae777ef86b7482ccb3282746f11628ec4e5bfc352e6377979c133bea85c5b2e3",
}
TARGETS = {"x86": ("i686", 0x14c), "x64": ("x86_64", 0x8664)}
GUI = {
    "desktop-launcher": "gdi32 advapi32", "file-browser": "shell32 comctl32",
    "system-panel": "gdi32", "control-center": "", "storage-viewer": "",
    "process-viewer": "psapi gdi32", "device-viewer": "setupapi cfgmgr32 advapi32",
    "service-viewer": "advapi32", "network-viewer": "iphlpapi ws2_32",
    "power-manager": "powrprof", "security-panel": "advapi32",
    "application-manager": "advapi32 shell32 comdlg32", "audio-manager": "winmm",
}
CONSOLE = {"nt-limited-launch": "advapi32", "catalog-membership": "wintrust",
           "file-trust": "wintrust", "driver-candidates": "setupapi"}
PROGRAMS = GUI | CONSOLE
START_MENU = "/ProgramData/Microsoft/Windows/Start Menu/Programs"
LINKS = (START_MENU + "/Startup/LinWin.cmd", "/Users/Public/Desktop/LinWin.cmd",
         START_MENU + "/LinWin.cmd")
START = b'@echo off\r\nstart "" "%SystemDrive%\\extras\\linwin\\desktop-launcher.exe"\r\n'
# A trailing ISO dot on extensionless files breaks FreeLoader's SYSTEM hive lookup.
ISO_RULES = ("iso_9660_level=3:deep_paths:long_paths:long_names:lowercase:full_ascii:"
             "no_force_dots:no_j_force_dots:omit_version:joliet_long_names:joliet_long_paths")


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def boot_menu(original):
    """Keep the original installer and debugging options available on request."""
    original = original.replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
    if original.count(b"DefaultOS=LiveImg_Debug\r\n") != 1 or b"[LiveImg]\r\n" not in original:
        raise ValueError("unexpected default or missing graphical live entry")
    live = original.split(b"[LiveImg]\r\n", 1)[1].split(b"\r\n[", 1)[0].upper()
    if b"BOOTTYPE=WINDOWS2003" not in live or b"/MININT" not in live or b"/DEBUG" in live:
        raise ValueError("unexpected graphical live entry")
    return (original.replace(b"DefaultOS=LiveImg_Debug\r\n", b"DefaultOS=LiveImg\r\n")
            .replace(b"TimeOut=10\r\n", b"TimeOut=3\r\n")
            .replace(b"TitleText=ReactOS Boot Media", b"TitleText=Lin-Win  -  ReactOS Live CD"))


def compile_native(arch, folder):
    prefix = TARGETS[arch][0] + "-w64-mingw32-gcc"
    cc = shutil.which(prefix + "-posix") or shutil.which(prefix)
    if not cc:
        raise FileNotFoundError(prefix)
    folder.mkdir()

    def build(name):
        source = ROOT / "native" / (name.replace("-", "_") + ".c")
        flags = ["-mwindows"] if name in GUI else []
        if name in GUI or "wmain(" in source.read_text(encoding="utf-8"):
            flags += ["-municode", "-UUNICODE"]
        subprocess.run([cc, "-std=c11", "-Os", "-s", "-static", "-Wall",
                        "-Wno-misleading-indentation", "-Werror=implicit-function-declaration",
                        "-Wl,--nxcompat,--dynamicbase,--no-insert-timestamp", *flags,
                        source, "-o", folder / (name + ".exe"),
                        *["-l" + lib for lib in PROGRAMS[name].split()]], check=True)
    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(build, PROGRAMS))
    return subprocess.check_output([cc, "-dumpfullversion"], text=True).strip()


def check_programs(folder, system, arch):
    """Check direct imports without running guest code on the build host."""
    import pefile
    libraries = {p.name.lower(): p for p in system.iterdir() if p.is_file()}
    exports = {}
    evidence = {}
    machine = TARGETS[arch][1]
    for name in sorted(PROGRAMS):
        binary = folder / (name + ".exe")
        flags = inspect(binary.read_bytes())
        if not (flags["aslr"] and flags["nx"]):
            raise ValueError(f"{name}: missing NX or dynamic base")
        with pefile.PE(str(binary), fast_load=True) as exe:
            if exe.FILE_HEADER.Machine != machine:
                raise ValueError(f"{name}: wrong architecture")
            exe.parse_data_directories(directories=[1])
            imports = 0
            for dll in exe.DIRECTORY_ENTRY_IMPORT:
                key = dll.dll.decode("ascii").lower()
                if key not in libraries:
                    raise ValueError(f"{name}: absent {key}")
                if key not in exports:
                    with pefile.PE(str(libraries[key]), fast_load=True) as module:
                        if module.FILE_HEADER.Machine != machine:
                            raise ValueError(f"{name}: wrong architecture for {key}")
                        module.parse_data_directories(directories=[0])
                        symbols = module.DIRECTORY_ENTRY_EXPORT.symbols
                        exports[key] = {s.name for s in symbols if s.name} | {s.ordinal for s in symbols}
                for imp in dll.imports:
                    ident = imp.name if imp.name is not None else imp.ordinal
                    if ident not in exports[key]:
                        raise ValueError(f"{name}: {key} lacks {ident!r}")
                    imports += 1
        evidence[binary.name] = {"sha256": digest(binary), "direct_imports": imports, **flags}
    return evidence


def iso(*args):
    subprocess.run(["xorriso", "-abort_on", "FAILURE", "-return_with", "SORRY", "32",
                    *args], check=True)


def build_image(base, out, arch, expected):
    base = base.resolve(strict=True)
    if digest(base) != expected:
        raise ValueError(f"unverified {arch} input ISO")
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(dir=out) as directory:
        tmp = Path(directory)
        payload, system = tmp / "payload", tmp / "system32"
        ini, startup, built = tmp / "freeldr.ini", tmp / "LinWin.cmd", tmp / "livecd.iso"
        iso("-osirrox", "on", "-indev", base, "-extract", "/freeldr.ini", ini,
            "-extract", "/reactos/system32", system)
        menu = boot_menu(ini.read_bytes())
        ini.unlink()
        ini.write_bytes(menu)
        startup.write_bytes(START)
        version = compile_native(arch, payload)
        evidence = check_programs(payload, system, arch)
        iso("-indev", base, "-outdev", built, "-boot_image", "any", "replay",
            "-joliet", "on", "-compliance", ISO_RULES,
            "-map", ini, "/freeldr.ini", "-map", payload, "/extras/linwin",
            *[arg for path in LINKS for arg in ("-map", startup, path)], "-commit", "-end")
        extracted = tmp / "extracted"
        iso("-osirrox", "on", "-indev", built, "-extract", "/extras/linwin", extracted,
            "-extract", "/freeldr.ini", tmp / "check.ini",
            *[arg for i, path in enumerate(LINKS) for arg in ("-extract", path, tmp / str(i))])
        if (tmp / "check.ini").read_bytes() != menu or any(
                (tmp / str(i)).read_bytes() != START for i in range(len(LINKS))):
            raise ValueError("boot menu or startup link changed in final image")
        for name, info in evidence.items():
            if digest(extracted / name) != info["sha256"]:
                raise ValueError(f"{name}: ISO content mismatch")
        sha = digest(built)
        report = {"arch": arch, "base_sha256": expected, "sha256": sha,
                  "mingw_gcc": version, "native": evidence}
        (out / "build.json").write_text(json.dumps(report, indent=2) + "\n")
        (out / "image.sha256").write_text(sha + "  livecd.iso\n")
        built.rename(out / "livecd.iso")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("arch", choices=TARGETS)
    p.add_argument("base", type=Path)
    p.add_argument("out", type=Path, help="new directory for image and reports")
    p.add_argument("--built-sha256", help="hash from a fresh trusted local or CI build")
    opt = p.parse_args()
    build_image(opt.base, opt.out, opt.arch, opt.built_sha256 or BASES[opt.arch])
