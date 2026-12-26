# Independent x64 EFI monitor

This target boots the Rust Executive and freestanding C++ HAL directly from
a FAT image. ReactOS media are built and tested separately. The six required
replies exercise the monitor after the firmware handoff.

## Reproduce the test on Linux

Install Python 3.11+, Rust 1.85.1, Clang with a Windows x64 backend, QEMU,
OVMF, dosfstools and mtools. See the [CI recipe](../../.github/workflows/executive-uefi.yml)
for the host packages and clean-build comparison. Run from the repository root.

```sh
rustup toolchain install 1.85.1 --profile minimal --target x86_64-unknown-uefi
cargo +1.85.1 test --manifest-path kernel/executive-rs/Cargo.toml
cargo +1.85.1 test --manifest-path kernel/executive-rs/Cargo.toml --release
cc -std=c11 -c tests/boot_abi.c -o /tmp/boot_abi.o
cargo +1.85.1 build --manifest-path boot/uefi-rs/Cargo.toml --target x86_64-unknown-uefi --release
python3 tools/uefi_smoke.py boot/uefi-rs/target/x86_64-unknown-uefi/release/linwin-uefi.efi results-efi
```

Set `LINWIN_CLANGXX` for a versioned compiler. Use `--code` and `--vars` to
choose a matching pair of 4 MiB OVMF files. Use a new output directory for
each invocation. No physical disk is required. Each guest has its own NVRAM
copy and an ephemeral disk overlay. Networking is disabled.

| Key | Expected COM1 reply |
| --- | --- |
| `?` | Monitor commands |
| `m` | Positive count of conventional pages |
| `l` | `Lin-Win executive online` read from the RAM filesystem |
| `s` | Thread 1 selected |
| `a` | XSDT address from a checksum-validated ACPI 2 RSDP |
| `v` | GOP resolution and stride, or zeros with no display controller |

The interactive monitor also accepts `p` for PCI inventory, `d` for a
legacy ATA read and `q` to halt. The default virtio disk is not an ATA disk.

## Evidence and limits

On 2026-12-26 the same EFI application built twice with Rust 1.85.1 and
Clang 19.1.7 had SHA-256
`2f366a50110eca6e595f24af38468f8afb9fc0f35b9eb57c23befc163943f09b`.
QEMU 10.0.13, Q35, TCG, one vCPU and Debian OVMF completed all six exchanges
with 256 MiB and VGA, 512 MiB without VGA, and 1024 MiB with VGA. The
corresponding page counts were 53281, 118857 and 249889. Values can change
with firmware. The runner records image, EFI, firmware and transcript hashes
in `report.json`. FAT timestamps may change between builds.

The monitor retains firmware mappings and the initial stack. It has no
preemptive task switch, user-mode process, persistent filesystem or desktop.
The test covers the independent VM target only. No physical PC is qualified.
