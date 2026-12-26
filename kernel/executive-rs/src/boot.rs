//! Firmware-independent boot contract. Physical addresses are not dereferenced here.
pub const BOOT_MAGIC: u64 = 0x4c494e57494e3031;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BootInfo {
    pub magic: u64,
    pub version: u32,
    pub size: u32,
    pub memory_map: u64,
    pub memory_map_bytes: u64,
    pub descriptor_bytes: u32,
    pub descriptor_version: u32,
    pub framebuffer: u64,
    pub framebuffer_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub pixel_format: u32,
}
impl BootInfo {
    pub fn valid(&self) -> bool {
        self.magic == BOOT_MAGIC
            && self.version == 1
            && self.size as usize == core::mem::size_of::<Self>()
            && self.memory_map != 0
            && self.memory_map % 8 == 0
            && self.descriptor_bytes >= 40
            && self.memory_map_bytes != 0
            && self.memory_map_bytes % u64::from(self.descriptor_bytes) == 0
            && self.memory_map.checked_add(self.memory_map_bytes).is_some()
            && (if self.framebuffer == 0 {
                self.framebuffer_bytes == 0
                    && self.width == 0
                    && self.height == 0
                    && self.stride == 0
                    && self.pixel_format == 0
            } else {
                self.framebuffer % 4 == 0
                    && self.width > 0
                    && self.height > 0
                    && self.stride >= self.width
                    && self.pixel_format <= 1
                    && u64::from(self.stride)
                        .checked_mul(u64::from(self.height))
                        .and_then(|n| n.checked_mul(4))
                        .map_or(false, |n| n <= self.framebuffer_bytes)
                    && self
                        .framebuffer
                        .checked_add(self.framebuffer_bytes)
                        .is_some()
            })
    }
}

// Keep v1 consumers working. This is a separate, optional argument, not a
// reinterpretation of additional bytes past a caller's 72-byte BootInfo.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AcpiInfo {
    pub version: u32,
    pub size: u32,
    pub rsdp: u64,
    pub xsdt: u64,
}

impl AcpiInfo {
    pub fn from_rsdp(address: u64, bytes: &[u8]) -> Option<Self> {
        // UEFI supplies a direct pointer. The 16-byte legacy BIOS scan step
        // does not constrain the alignment of the byte slice in OVMF.
        if address == 0 {
            return None;
        }
        address.checked_add(bytes.len() as u64)?;
        let xsdt = crate::rsdp::xsdt(bytes).ok()?;
        Some(Self {
            version: 1,
            size: core::mem::size_of::<Self>() as u32,
            rsdp: address,
            xsdt,
        })
    }
}

// Read only type, physical base and page count. A future descriptor may
// include additional fields beyond the 40-byte prefix.
pub fn acpi_range(map: &[u8], stride: usize, address: u64, len: u64) -> bool {
    if stride < 40 || map.len() % stride != 0 || address == 0 || len == 0 {
        return false;
    }
    let Some(end) = address.checked_add(len) else {
        return false;
    };
    map.chunks_exact(stride).any(|d| {
        let ty = u32::from_le_bytes(d[0..4].try_into().unwrap());
        let start = u64::from_le_bytes(d[8..16].try_into().unwrap());
        let pages = u64::from_le_bytes(d[24..32].try_into().unwrap());
        matches!(ty, 9 | 10)
            && start % 4096 == 0
            && start <= address
            && pages
                .checked_mul(4096)
                .and_then(|n| start.checked_add(n))
                .is_some_and(|stop| end <= stop)
    })
}

/// Space for the map itself plus eight extra descriptors for pool growth.
pub fn map_capacity(required: usize, stride: usize) -> Option<usize> {
    if required == 0 || stride < 40 || stride > u32::MAX as usize {
        return None;
    }
    required
        .checked_add(stride.checked_mul(8)?)
        .filter(|n| *n <= isize::MAX as usize)
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<BootInfo>() == 72 && align_of::<BootInfo>() == 8);
    assert!(offset_of!(BootInfo, memory_map) == 16);
    assert!(offset_of!(BootInfo, framebuffer) == 40);
    assert!(offset_of!(BootInfo, pixel_format) == 68);
    assert!(size_of::<AcpiInfo>() == 24 && offset_of!(AcpiInfo, rsdp) == 8);
};

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> BootInfo {
        BootInfo {
            magic: BOOT_MAGIC,
            version: 1,
            size: 72,
            memory_map: 4096,
            memory_map_bytes: 96,
            descriptor_bytes: 48,
            descriptor_version: 1,
            framebuffer: 0,
            framebuffer_bytes: 0,
            width: 0,
            height: 0,
            stride: 0,
            pixel_format: 0,
        }
    }
    #[test]
    fn header_and_map_are_strict() {
        let b = sample();
        assert!(b.valid());
        for v in [
            BootInfo { magic: 0, ..b },
            BootInfo { size: 71, ..b },
            BootInfo { version: 2, ..b },
            BootInfo {
                descriptor_bytes: 0,
                ..b
            },
            BootInfo {
                memory_map: 4097,
                ..b
            },
            BootInfo {
                memory_map_bytes: 97,
                ..b
            },
            BootInfo {
                memory_map: u64::MAX - 7,
                ..b
            },
            BootInfo {
                pixel_format: 1,
                ..b
            },
        ] {
            assert!(!v.valid());
        }
    }
    #[test]
    fn padded_rgb_and_bgr() {
        let b = BootInfo {
            framebuffer: 0x10000,
            framebuffer_bytes: 48,
            width: 3,
            height: 3,
            stride: 4,
            ..sample()
        };
        assert!(
            b.valid()
                && BootInfo {
                    pixel_format: 1,
                    ..b
                }
                .valid()
        );
        for v in [
            BootInfo {
                pixel_format: 2,
                ..b
            },
            BootInfo {
                framebuffer_bytes: 47,
                ..b
            },
            BootInfo { stride: 2, ..b },
            BootInfo {
                framebuffer: 0x10001,
                ..b
            },
        ] {
            assert!(!v.valid());
        }
    }
    #[test]
    fn grow_beyond_initial_map_without_wrapping() {
        assert_eq!(map_capacity(131072, 48), Some(131456));
        for (n, s) in [(0, 48), (42, 39), (usize::MAX, 48), (10, usize::MAX)] {
            assert_eq!(map_capacity(n, s), None);
        }
    }
    #[test]
    fn acpi_pointer_cannot_escape_its_descriptor() {
        let mut d = [0u8; 96];
        d[48] = 9;
        d[57] = 0x20;
        d[72] = 1;
        assert!(acpi_range(&d, 48, 0x2fd0, 36));
        assert!(!acpi_range(&d, 48, 0x2ff0, 36));
        assert!(!acpi_range(&d, 48, u64::MAX, 36));
        assert!(!acpi_range(&d[..95], 48, 0x2000, 36));
        d[48] = 7;
        assert!(!acpi_range(&d, 48, 0x2000, 36));
    }
    #[test]
    fn rsdp_must_have_both_checksums() {
        let mut b = [0u8; 36];
        b[..8].copy_from_slice(b"RSD PTR ");
        b[15] = 2;
        b[20] = 36;
        b[25] = 0x20;
        let checksum = |x: &[u8]| x.iter().fold(0u8, |a, b| a.wrapping_sub(*b));
        b[8] = checksum(&b[..20]);
        b[32] = checksum(&b);
        assert_eq!(AcpiInfo::from_rsdp(0x0f77d014, &b).unwrap().xsdt, 0x2000);
        assert_eq!(AcpiInfo::from_rsdp(0x1000, &b).unwrap().xsdt, 0x2000);
        assert!(AcpiInfo::from_rsdp(0x1000, &b[..35]).is_none());
        b[31] ^= 1;
        assert!(AcpiInfo::from_rsdp(0x1000, &b).is_none());
        b[31] ^= 1;
        b[9] ^= 1;
        b[32] = 0;
        b[32] = checksum(&b);
        assert!(AcpiInfo::from_rsdp(0x1000, &b).is_none());
    }
}
