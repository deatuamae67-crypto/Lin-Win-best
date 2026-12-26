# One-document Linux guest

This is an offline host-side utility for trusted, powered-off Lin-Win test disks. It never gives Linux the NT disk. A temporary initramfs holds one selected input, a fixed request, a static Rust worker and static BusyBox. QEMU has no NIC, shared folders or drives. The shell bootstrap is constant. The Rust worker runs seven fixed argument lists as UID and GID 65534. The serial response uses the existing guest-protocol framing on a different channel from boot output.

## Build and run

Use an x86_64 Linux host with Python 3.11+, Rust 1.85.1, the static C runtime, QEMU, mtools, qemu-utils and a trusted static BusyBox with sh, tr, wc, sha256sum, dos2unix, unix2dos, echo, poweroff and stty. The tested kernel came from [build 51804495416](https://github.com/deatuamae67-crypto/Lin-Win-best/actions/runs/51804495416) and has SHA-256 `33bd4f6bd001900de3bf4b3f2e1f77d7a6546b9d3224467c3f80d7a5904e8876`. For another trusted build with initramfs and serial support, supply its independently established digest via `--kernel-sha256`.

```sh
RUSTFLAGS='-C target-feature=+crt-static' cargo build --locked --release \
  --manifest-path crates/Cargo.toml -p guest-protocol --bin guest-document \
  --target x86_64-unknown-linux-gnu
HELPER="${CARGO_TARGET_DIR:-crates/target}/x86_64-unknown-linux-gnu/release/guest-document"
BUSYBOX="$(command -v busybox)"
KERNEL=/path/to/arch/x86/boot/bzImage
python3 tools/linux_document.py bytes input.txt count.txt \
  --kernel "$KERNEL" --busybox "$BUSYBOX" --helper "$HELPER"
python3 tools/desktop_document.py desktop.qcow2 copy.qcow2 teste.txt linux.txt uppercase \
  --kernel "$KERNEL" --busybox "$BUSYBOX" --helper "$HELPER"
```

The second command requires an existing `teste.txt` in the installed test account's Documents folder. Shut down the VM first. A new standalone disk is returned. Boot the returned copy in QEMU using the same parameters as the original. No disk replacement is performed. Choose new output names even if only capitalization differs.

- `unix-text` returns UTF-8 without a BOM and uses LF line endings.
- `windows-text` returns UTF-8 with a BOM and CRLF line endings for older editors.
- Both text conversions accept strict UTF-8 and BOM-marked UTF-16 in either byte order. The host decodes to UTF-8, the Linux utility converts line endings, and the host checks the exact result before applying the output BOM. Neither adds a final newline. A bare CR, NUL, extra BOM, invalid encoding or oversized result fails before boot.
- `lines` counts LF bytes with wc. An unterminated final line adds no LF.
- `sha256` hashes the original file bytes with sha256sum and returns the standard input checksum line.
- `lowercase` converts ASCII A-Z to a-z with tr.
- `bytes` runs `wc -c` and returns the byte count followed by a newline.
- `uppercase` runs `tr a-z A-Z` under the C locale. It uppercases ASCII and preserves all other bytes. It does not implement Unicode case folding.
- The input limit is 24 KiB. File names in disk mode must be plain .txt basenames. Only the fixed test profile and standalone 2 GiB images are supported. Temporary storage can require several GiB.
- The host validates the request ID, lengths, completion marker, exit code, stderr and expected result. The request ID correlates a response to a job. It provides no authentication against a malicious guest. Only use trusted disk images, kernels, workers and BusyBox binaries.

## Reproduce the seven guest checks

After building the helper and setting the variables above, run from the project root.

```sh
export KERNEL HELPER BUSYBOX
LINWIN_DOCUMENT_VM=1 python3 -m unittest discover -s tests -p test_linux_document_vm.py
```

These tests boot a real Linux guest once for each operation. Without the opt-in flag the VM test is skipped.

## Measured path

QEMU 10.0.13, TCG, 512 MiB Linux guest, static Rust 1.85.1 helper and Debian BusyBox 1.37. The document created in the Lin-Win x64 VM contained `linwin 2026`. The two Linux runs returned 11 bytes and `LINWIN 2026` respectively. The converted document reopened in Win32 Notepad beside the unchanged original. The automated disk-copy path passed qemu-img check and sector comparison, retained the input image hash and rejected a second output named `Linux.txt` beside `linux.txt`. A UTF-8 test preserved the accented byte sequence. In a later test, all seven operations returned validated results in separate VMs. Two new disk copies carried a UTF-16 document through LF UTF-8 and back to BOM-prefixed CRLF UTF-8. Both prior disks retained their hashes. The final disk retained all three exact files, including accented text and CJK characters without a final newline. There is no arbitrary application execution or live desktop-to-guest channel here.
