# Native PCI inventory
The post-UEFI monitor command p enumerates PCI functions using legacy x86 configuration mechanism 1 via the C++ HAL. Reports vendor, device and class IDs. Read-only; no BAR sizing, MMIO, IRQ, DMA, ECAM or driver binding. Intended for compatible x86 machines and QEMU. Build and runtime unverified.
