# GOP and ACPI discovery
The x64 UEFI entry discovers GOP RGB/BGR modes and ACPI 2 RSDP address before exit, updates the handover map metadata after exit and paints a green status stripe. ACPI is discovered only, not parsed or passed in the ABI. Firmware mappings are retained; no independent page tables or graphical console. Toolchain pinned locally; build and hardware execution not yet verified.
