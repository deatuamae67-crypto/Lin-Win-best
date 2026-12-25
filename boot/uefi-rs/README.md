# v0.1 firmware entry prototype
Build with stable Rust and the x86_64-unknown-uefi target:
```sh
rustup target add x86_64-unknown-uefi
cargo build --manifest-path boot/uefi-rs/Cargo.toml --target x86_64-unknown-uefi --release
```
Copy the resulting linwin-uefi.efi to EFI/BOOT/BOOTX64.EFI on a FAT EFI system partition for experimental firmware execution. The entry initializes an executive handle table and prints through firmware text output, then returns to firmware. It does not exit boot services, establish page tables, initialize a framebuffer, or boot an independent kernel. The existing ReactOS ISO remains separate. No release certification or hardware validation is implied.
