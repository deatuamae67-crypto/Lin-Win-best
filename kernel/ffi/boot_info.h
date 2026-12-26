#ifndef LINWIN_BOOT_INFO_H
#define LINWIN_BOOT_INFO_H
#include <stdint.h>
#define LINWIN_BOOT_MAGIC UINT64_C(0x4c494e57494e3031)
typedef struct linwin_boot_info {
 uint64_t magic; uint32_t version,size;
 uint64_t memory_map,memory_map_bytes;
 uint32_t descriptor_bytes,descriptor_version;
 uint64_t framebuffer,framebuffer_bytes;
 uint32_t width,height,stride,pixel_format;
} linwin_boot_info;
/* Separate optional argument. A null pointer means no verified RSDP. */
typedef struct linwin_acpi_info {
 uint32_t version, size;
 uint64_t rsdp, xsdt;
} linwin_acpi_info;
#endif
