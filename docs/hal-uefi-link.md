# C++ HAL linkage

Clang builds a freestanding x64 COFF object with no red zone, exceptions,
RTTI or C++ runtime. The Rust EFI image links it through the C ABI for
serial I/O, CPU control and read-only hardware probes. Release links disable
the timestamp and directory-dependent CodeView ID. The [build test](../.github/workflows/executive-uefi.yml)
compares two clean outputs and runs the final application in QEMU.
