#include <stddef.h>
#include "../kernel/ffi/boot_info.h"
_Static_assert(sizeof(linwin_boot_info) == 72, "BootInfo v1 size");
_Static_assert(_Alignof(linwin_boot_info) == 8, "BootInfo x64 alignment");
_Static_assert(offsetof(linwin_boot_info, memory_map) == 16, "map");
_Static_assert(offsetof(linwin_boot_info, framebuffer) == 40, "framebuffer");
_Static_assert(offsetof(linwin_boot_info, pixel_format) == 68, "format");
_Static_assert(sizeof(linwin_acpi_info) == 24, "AcpiInfo v1 size");
_Static_assert(offsetof(linwin_acpi_info, rsdp) == 8, "RSDP");
_Static_assert(LINWIN_BOOT_MAGIC == UINT64_C(0x4c494e57494e3031), "magic");
