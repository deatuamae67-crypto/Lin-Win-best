# C++ HAL linkage
The UEFI Rust binary now builds the freestanding serial HAL as an x64 COFF object with clang++ and links it directly. Rust invokes C ABI initialization, byte output and terminal halt. Requires clang++ on PATH or LINWIN_CLANGXX. No C++ runtime, exceptions or RTTI. Compilation and execution have not been verified. This does not implement MMU, interrupt controllers or user mode.
