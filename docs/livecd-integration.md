# Lin-Win desktop on ReactOS

## Run the desktop

Use QEMU for x86_64 with TCG, a PC machine, 1 CPU, 1024 MiB RAM and standard VGA. Keep the network off and avoid physical disks, shared folders and USB passthrough. The installed evaluation image uses an administrator account. Use only disposable data.

The LiveCD starts the graphical entry. Keep the English wizard settings, choose Next, then **Run ReactOS Live CD**. Do not select Install. A Live session loses its changes at restart. For a persistent session, use the separate x64 disk. On Linux, place [start-desktop.sh](../tools/start-desktop.sh) beside `desktop.qcow2` and run it with `sh`. On Windows use [start-desktop.cmd](../tools/start-desktop.cmd) with QEMU in Program Files. The scripts use the same BIOS/IDE design. The Windows host script still needs validation on Windows.

F6 toggles the launcher language. Ctrl+F searches Portuguese and English titles. Press Enter to open the first match. The operating system and application windows may remain in English. Closing the launcher leaves the underlying shell available. Use LinWin.cmd to reopen it. Shut down the guest before copying a disk.

| Action | Key |
|---|---|
| New text document in Files | Ctrl+N, name, Enter |
| New folder | Ctrl+Shift+N, name, Enter |
| Select the address bar, including relative paths | Ctrl+L |
| Back, forward or parent folder | Alt+Left, Alt+Right or Alt+Up |
| Create or close a tab | Ctrl+T or Ctrl+W |
| Refresh or rename a selection | F5 or F2 |
| Switch windows from the launcher | F8 |
| Select the Files filter | Ctrl+F |
| Next or previous tab | Ctrl+Tab or Ctrl+Shift+Tab |
| Copy, cut or paste a file in the list | Ctrl+C, Ctrl+X, Ctrl+V |
| UTF-8 preview of the selected file | Ctrl+P |

Files has a drive selector and up to eight tabs. Each tab keeps sixteen folder visits in memory. Enter applies the filter without regard to case. Escape in the filter clears it. Back, Forward and tab switches restore the last applied filter and selection. A new tab starts in the same folder with an independent history.

On a disposable copy of the installed x64 desktop with the native programs from `01de544`, QEMU showed the filter and selection restored after Alt+Up and Alt+Left. Alt+Right, relative paths, the unavailable folder dialog, Ctrl+Tab, Ctrl+Shift+Tab and Ctrl+W were exercised. A text file was created with Ctrl+N, saved in Notepad, copied into a new folder and read with Ctrl+P. The launcher F8 menu switched back to Files. This was a separate run from the ISO measurements below. A subsequent change restores the viewport after selecting the file. The Win32 list box regression test covers off-screen selections.

## Image-specific observations

Built from ReactOS `1a3f374a7afc72d3ccccf9e5ee242532a747b69e` with MinGW GCC 14 POSIX and the native components at `f4e7211b05ba2634c65b78e9b2c05d217a7f4226`. QEMU 10.0.13 on Linux, TCG, one CPU, no NIC. The LiveCDs have no writable disk. The installed VM uses an independent 2 GiB FAT/IDE disk. Measured local media differ from the Actions builds, which also include the Rust and test payloads. Validate each build separately.

| Artifact | SHA-256 |
|---|---|
| Live x86 | `b4b95188944465a3d1d22535030179b5d84ead17637a22e334f0fc1e274ceca1` |
| Live x64 | `725278231a56af3080ce560e37398fa9e27bb0b8fdba34a90d5ce0a583400277` |
| Installed x64 disk before first use | `65fbd23d2548eebc4de3986eb918714bc1641cd9531c81bc4743489ce0e18a38` |

The cumulative event log below records seconds from VM start. This is a functional run under emulation with concurrent workloads. It is unsuitable for comparing hardware performance.

| Boot | Locale | Live choice | Lin-Win Desktop | Files |
|---|---:|---:|---:|---:|
| x86 BIOS | 133.4 | 136.4 | 153.2 | 160.8 |
| x64 BIOS | 226.6 | 229.4 | 243.3 | 249.2 |
| x64 OVMF 4M | 220.0 | 222.8 | 236.5 | 242.3 |

One earlier x86 run received repeated keystrokes and failed to open Files. The recorded x86 pass uses the same ISO with a slower input sequence. The harness requires independent visual signals for all four stages. Each evidence bundle includes result.json and the four screenshots.

The installed disk was booted via a writable overlay. A document created through Files was saved in Notepad. After a clean shutdown the FAT file contained the exact 11 test bytes. On the second boot the launcher restored Portuguese and the document reopened with the same content. Calculator evaluated 6 × 7 as 42. Paint opened. This does not certify every application, driver, filesystem operation or power transition.

## Rebuilding from pinned inputs

Use Python 3.11 or newer, pefile 2024.8.26, xorriso, both MinGW-w64 POSIX compilers, QEMU, ImageMagick, Tesseract English and OVMF for UEFI. Supply the original trusted BootCDs, or a fresh CI build with a separately verified digest passed as `--built-sha256`. The two default hashes are in [live_desktop.py](../tools/live_desktop.py).

```sh
python3 tools/live_desktop.py x86 x86/bootcd.iso out-x86
python3 tools/live_desktop.py x64 x64/bootcd.iso out-x64
python3 tools/smoke_live_desktop.py out-x86/livecd.iso bios-x86 --timeout 550
python3 tools/smoke_live_desktop.py out-x64/livecd.iso bios-x64 --timeout 550
python3 tools/smoke_live_desktop.py out-x64/livecd.iso uefi-x64 --ovmf /usr/share/OVMF --timeout 550
```

The runner opens only an optical disk and disposable firmware variables. It checks the GUI via QMP screenshots. The builder checks 17 PE architectures, ASLR/NX declarations, direct imports against the libraries on the actual ISO, three startup paths, and executable hashes after repacking. Direct imports cannot establish the behavior of an API.

## Building the persistent disk

This is a dedicated VM facility. **The regression CD is unattended and formats the first disk. Never boot it on physical hardware.** Only use the provided launcher with a new directory. It has no option for an existing destination disk.

1. Prepare a disposable source copy of the exact ReactOS revision above. The working submodule stays clean. Build the amd64 probe below and generate a fresh 32-character lowercase hexadecimal run ID. Keep the ID and the exact binary for verification.
2. Run `stage_vm_disk.py` on that disposable copy before configuring ReactOS. Build the amd64 `bootcdregtest` target with the pinned project's MSVC/Ninja procedure. Retain the ISO privately. The separate `--negative` option must be applied at both staging and installation with a fresh ID and destination.
3. On Linux install libarchive-tools, mtools, qemu-utils and the dependencies above. Run `install_vm.py`. It checks the PE, script, cabinet, directory mapping and RunOnce before QEMU starts. The graphical setup and installed test run with no installation CD. The normal FreeLoader entry is selected only on that disposable test disk.
4. A successful positive run creates `new-run/desktop/desktop.qcow2`. The builder verifies the native imports, installs the launcher, removes the test payload from its copy and compares raw and qcow2 byte content. Keep the original test disk and logs separate.

```sh
CC=x86_64-w64-mingw32-gcc-posix
"$CC" -O2 -Wall -Wextra -Werror -Dmain=linwin_behavior -c tests/windows/behavior_probe.c -o behavior.o
"$CC" -O2 -s -static behavior.o tests/windows/installed_probe.c -ladvapi32 -o linwin-probe.exe
RUN=$(python3 -c 'import uuid; print(uuid.uuid4().hex)')
python3 tools/stage_vm_disk.py /path/to/disposable-reactos linwin-probe.exe --run-id "$RUN"
# Build bootcdregtest from that staged tree before the next command.
python3 tools/install_vm.py build/bootcdregtest.iso linwin-probe.exe "$RUN" new-run
```

The observed local regression CD was rebuilt from the prior test ISO's cabinet with a new test PE. The clean source build above remains a separate validation target. The measured positive ISO was `d3f6bfd6bb6d9e1ded4c5dd2d5fb8c94d13743e1a347bbe2ea272a244acdd1ab`. The negative ISO was `8bcc286857731d25a9604270d99f4fd7e6d0b512e9e528e42d9ff547799c9cc6`. Both installed PE hashes matched `c7e0fa551706068199b6a1a8b50b7a5af318c126f76a182994e6596564c53b16`.

| Run ID | CPUs | FAT and serial transcript |
|---|---:|---|
| `159078171c934b06ba6e51d6c623583b` | 1 | BEGIN, EXIT 0, END |
| `4cfc0da818fe45578effb0374ffb0dac` | 2 | BEGIN, EXIT 73, END |

Each also wrote its matching START file. The PE opened guest COM2. The bytes appeared in QEMU's first UART log on these runs. The checker accepts exactly one complete channel and never assembles a pass from multiple channels. Replaying the positive ISO into a fresh empty disk through the automated installer took 415.1 s and produced another structurally checked standalone disk. These runs differ in CPU count and expected result, so they cannot prove general multiprocessor behavior.
