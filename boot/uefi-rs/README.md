# Independent x64 EFI monitor

This target boots the Rust Executive and freestanding C++ HAL directly from
a FAT image. ReactOS media are built and tested separately. The eight required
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
| `m` | Total managed pages after reservations |
| `l` | `Lin-Win executive online` read from the RAM filesystem |
| `s` | Thread 1 selected |
| `a` | XSDT address from a checksum-validated ACPI 2 RSDP |
| `b` | Allocate a frame and report its physical address and remaining free count |
| `f` | Release the most recently held frame and report the restored count |
| `v` | GOP resolution and stride, or zeros with no display controller |

The interactive monitor also accepts `p` for PCI inventory, `d` for a
legacy ATA read and `q` to halt. The default virtio disk is not an ATA disk.

## Physical memory after firmware exit

The loader requests one bit per eligible 4 KiB frame in LoaderData. It rereads
the memory map after changing pool allocations and uses the final key for exit.
The Executive rejects overlapping usable descriptors and invalid arithmetic.
It starts with conventional memory only. Loader and firmware allocations,
including active code, stack and page table storage, stay reserved. The low
MiB, live stack window, CR3 root, map, bitmap, ACPI pointers and framebuffer
also have explicit exclusions. Holes do not enlarge the bitmap.

The current bounds are 4096 firmware descriptors, 256 managed ranges including
splits, a 64 MiB bitmap and 16 concurrent holds in the interactive monitor.
An unusable map halts boot. The single-core allocator tracks ownership after
exit. The monitor never writes to the returned addresses. Mapping pages,
using an independent stack and switching page tables are separate work.

## Evidence and limits

With source `e4979a8`, two clean Rust 1.85.1 builds with Clang 19 produced EFI
SHA-256 `48bf4a6dd96cbe57d01735bbe0251024334ae4436fa17ebdb7d5c7b05ebdd001`.
All 85 Executive tests passed in both profiles. The QEMU 10.0.13 Q35 guests
completed eight live exchanges each. The same 4 KiB frame at 1048576 was
allocated and returned within each machine.

| RAM | Display | Initially free | After b | After f |
| --- | --- | ---: | ---: | ---: |
| 256 MiB | VGA | 53275 | 53274 | 53275 |
| 512 MiB | None | 118849 | 118848 | 118849 |
| 1024 MiB | VGA | 249877 | 249876 | 249877 |

### Earlier six-command baseline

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
