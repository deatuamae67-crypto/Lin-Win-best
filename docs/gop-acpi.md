# GOP and ACPI discovery

The firmware entry accepts RGB/BGR modes with a bounded 32-bit framebuffer
and padded scan lines. The monitor draws a status stripe when available.
The ACPI 2 pointer must fall within ACPI reclaimable or NVS memory. The
loader checks the 36-byte RSDP signature, length and both checksums before
passing a separate versioned AcpiInfo argument. This preserves the 72-byte
BootInfo v1 layout. The monitor displays the advertised XSDT address without
dereferencing it. Other ACPI table validation and physical hardware remain
outside the [boot test](../boot/uefi-rs/).
