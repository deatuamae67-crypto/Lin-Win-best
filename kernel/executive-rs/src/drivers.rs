//! Device windows are granted by the kernel. A process supplies only a token
//! and a relative offset or IRQ number. There is no DMA operation in this API.
use crate::{mmio_range, Error, Handle, Table, SIGNAL, WRITE};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct DeviceGrant {
    pub mmio_base: u64,
    pub mmio_size: u64,
    pub irq_line: u32,
    pub reserved: u32,
}
pub use DeviceGrant as BlockDeviceGrant;

impl DeviceGrant {
    pub fn permits(&self, addr: u64, len: u64) -> bool {
        len > 0
            && addr >= self.mmio_base
            && addr
                .checked_add(len)
                .zip(self.mmio_base.checked_add(self.mmio_size))
                .is_some_and(|(a, b)| a <= b)
    }
    fn valid(self) -> bool {
        self.reserved == 0
            && self.irq_line < 16
            && self.mmio_base != 0
            && self.mmio_size % 4 == 0
            && mmio_range::address(self.mmio_base, self.mmio_size, 0, 4).is_some()
    }
    // Both ranges were checked for overflow at bind time.
    fn conflicts(self, other: Self) -> bool {
        self.irq_line == other.irq_line
            || (self.mmio_base < other.mmio_base + other.mmio_size
                && other.mmio_base < self.mmio_base + self.mmio_size)
    }
}

#[derive(Clone, Copy)]
struct Binding {
    pid: u32,
    handle: Handle,
    grant: DeviceGrant,
}

/// One persistent registry per machine. Releasing a binding keeps its
/// generation history, including when a task ID is reused after a fault.
pub struct Registry<const N: usize> {
    handles: Table<N>,
    bindings: [Option<Binding>; N],
}

impl<const N: usize> Registry<N> {
    pub const fn new() -> Self {
        Self {
            handles: Table::new(),
            bindings: [None; N],
        }
    }
    pub fn bind(&mut self, pid: u32, grant: DeviceGrant) -> Result<u64, Error> {
        if pid == 0 || !grant.valid() {
            return Err(Error::Invalid);
        }
        if self
            .bindings
            .iter()
            .flatten()
            .any(|b| b.grant.conflicts(grant))
        {
            return Err(Error::Denied);
        }
        let index = self
            .bindings
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Full)?;
        let handle = self.handles.insert(index as u64 + 1, WRITE | SIGNAL)?;
        self.bindings[index] = Some(Binding { pid, handle, grant });
        Ok((u64::from(handle.generation) << 32) | u64::from(handle.slot))
    }
    fn get(&self, pid: u32, token: u64, right: u32) -> Result<DeviceGrant, Error> {
        let handle = Handle {
            slot: token as u32,
            generation: (token >> 32) as u32,
        };
        let index = self.handles.resolve(handle, right)? - 1;
        let b = self
            .bindings
            .get(index as usize)
            .copied()
            .flatten()
            .ok_or(Error::Invalid)?;
        if b.pid != pid || b.handle != handle {
            return Err(Error::Denied);
        }
        Ok(b.grant)
    }
    /// Only the trusted device backend uses the returned address.
    pub fn write32(&self, pid: u32, token: u64, offset: u64) -> Result<u64, Error> {
        let g = self.get(pid, token, WRITE)?;
        mmio_range::address(g.mmio_base, g.mmio_size, offset, 4).ok_or(Error::Denied)
    }
    /// Observation only. Masking, routing and acknowledgment stay in the HAL.
    pub fn observe(&self, pid: u32, token: u64, irq: u64) -> Result<(), Error> {
        let g = self.get(pid, token, SIGNAL)?;
        if irq != u64::from(g.irq_line) {
            return Err(Error::Denied);
        }
        Ok(())
    }
    pub fn revoke_task(&mut self, pid: u32) -> Result<usize, Error> {
        let mut count = 0;
        for slot in &mut self.bindings {
            if let Some(b) = *slot {
                if b.pid == pid {
                    self.handles.close(b.handle)?;
                    *slot = None;
                    count += 1;
                }
            }
        }
        Ok(count)
    }
}

pub trait BlockDriver {
    fn read_sector(&self, lba: u64, out: &mut [u8; 512]) -> Result<(), Error>;
    fn write_sector(&mut self, lba: u64, data: &[u8; 512]) -> Result<(), Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    const DISPLAY: DeviceGrant = DeviceGrant {
        mmio_base: 4096,
        mmio_size: 64,
        irq_line: 0,
        reserved: 0,
    };
    #[test]
    fn refuses_bad_windows_before_using_a_slot() {
        let mut r = Registry::<1>::new();
        assert_eq!(r.bind(0, DISPLAY), Err(Error::Invalid));
        for g in [
            DeviceGrant {
                mmio_base: 0,
                ..DISPLAY
            },
            DeviceGrant {
                mmio_base: 1,
                ..DISPLAY
            },
            DeviceGrant {
                mmio_base: u64::MAX - 3,
                ..DISPLAY
            },
            DeviceGrant {
                mmio_size: 0,
                ..DISPLAY
            },
            DeviceGrant {
                mmio_size: 7,
                ..DISPLAY
            },
            DeviceGrant {
                irq_line: 16,
                ..DISPLAY
            },
            DeviceGrant {
                reserved: 1,
                ..DISPLAY
            },
        ] {
            assert_eq!(r.bind(1, g), Err(Error::Invalid));
        }
        assert!(r.bind(1, DISPLAY).is_ok());
    }
    #[test]
    fn checks_task_offset_width_and_irq_without_truncating() {
        let mut r = Registry::<1>::new();
        let k = r.bind(10, DISPLAY).unwrap();
        assert_eq!(r.write32(10, k, 0), Ok(4096));
        assert_eq!(r.write32(10, k, 60), Ok(4156));
        for off in [1, 61, 64, u64::MAX - 3, u64::MAX] {
            assert_eq!(r.write32(10, k, off), Err(Error::Denied));
        }
        assert_eq!(r.write32(11, k, 0), Err(Error::Denied));
        assert_eq!(r.observe(11, k, 0), Err(Error::Denied));
        assert_eq!(r.observe(10, k, 0), Ok(()));
        assert_eq!(r.observe(10, k, 1 << 32), Err(Error::Denied));
        assert_eq!(r.write32(10, k ^ 1, 0), Err(Error::Invalid));
    }
    #[test]
    fn rejects_overlaps_and_irq_aliasing_preserves_other_owner() {
        let mut r = Registry::<2>::new();
        let a = r.bind(1, DISPLAY).unwrap();
        for base in [4092, 4096, 4100, 4156] {
            assert_eq!(
                r.bind(
                    2,
                    DeviceGrant {
                        irq_line: 1,
                        mmio_base: base,
                        ..DISPLAY
                    }
                ),
                Err(Error::Denied)
            );
        }
        assert_eq!(
            r.bind(
                2,
                DeviceGrant {
                    mmio_base: 4160,
                    ..DISPLAY
                }
            ),
            Err(Error::Denied)
        );
        let b = r
            .bind(
                2,
                DeviceGrant {
                    mmio_base: 4160,
                    irq_line: 1,
                    ..DISPLAY
                },
            )
            .unwrap();
        assert_eq!(
            r.bind(
                3,
                DeviceGrant {
                    mmio_base: 8192,
                    irq_line: 2,
                    ..DISPLAY
                }
            ),
            Err(Error::Full)
        );
        assert_eq!(r.revoke_task(1), Ok(1));
        assert_eq!(r.write32(1, a, 0), Err(Error::Invalid));
        assert_eq!(r.observe(2, b, 1), Ok(()));
        assert_eq!(r.write32(2, b, 0), Ok(4160));
    }
    #[test]
    fn exit_closes_all_grants_and_pid_reuse_never_revives_old_tokens() {
        let mut r = Registry::<2>::new();
        let a = r.bind(3, DISPLAY).unwrap();
        let b = r
            .bind(
                3,
                DeviceGrant {
                    mmio_base: 8192,
                    irq_line: 2,
                    ..DISPLAY
                },
            )
            .unwrap();
        assert_eq!(r.revoke_task(3), Ok(2));
        assert_eq!(r.revoke_task(3), Ok(0));
        let next = r.bind(3, DISPLAY).unwrap();
        for old in [a, b] {
            assert_ne!(next, old);
            assert_eq!(r.write32(3, old, 0), Err(Error::Invalid));
            assert_eq!(r.observe(3, old, 0), Err(Error::Invalid));
        }
    }
}
