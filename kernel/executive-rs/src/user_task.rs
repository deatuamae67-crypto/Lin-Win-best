//! Minimal address-space contract for the built-in user diagnostic.
//! One RX page and one RW/NX page. Kernel mappings remain supervisor-only.
use crate::{
    frames::Frames,
    paging::page_entry,
    user_memory::{validate, Region},
    wx::Text,
    Error,
};

pub const SLOT: usize = 254;
pub const BASE: u64 = (SLOT as u64) << 39;
pub const CODE: u64 = BASE + 4096;
pub const STACK: u64 = BASE + 3 * 4096;
pub const TOP: u64 = STACK + 4096;
pub const SIZE: usize = 5;
pub const MAX_WRITE: usize = 64;

pub struct Pages {
    frames: [u64; SIZE],
    code: u64,
}

impl Pages {
    /// Four private page tables and one user data page. Code is shared
    /// read-only with one dedicated aligned page inside the EFI text range.
    pub fn reserve<const N: usize>(
        pool: &mut Frames<'_, N>,
        existing: u64,
        text: Text,
        code: u64,
    ) -> Result<Self, Error> {
        if existing != 0
            || code == 0
            || code & 4095 != 0
            || code < text.start
            || code.checked_add(4096).map_or(true, |end| end > text.end)
        {
            return Err(Error::Denied);
        }
        if pool.available() < SIZE {
            return Err(Error::Full);
        }
        let mut frames = [0; SIZE];
        for i in 0..SIZE {
            let frame = pool.allocate();
            if let Ok(value) = frame {
                frames[i] = value;
                if value > 0 && value < 1 << 47 && !(text.start..text.end).contains(&value) {
                    continue;
                }
            }
            let count = i + usize::from(frame.is_ok());
            for &p in &frames[..count] {
                pool.release(p)?;
            }
            return Err(Error::Invalid);
        }
        Ok(Self { frames, code })
    }

    pub fn frame(&self, i: usize) -> u64 {
        self.frames[i]
    }

    pub fn leaf(&self, slot: usize) -> Result<u64, Error> {
        match slot {
            1 => page_entry(self.code, false, true, true),
            3 => page_entry(self.frames[4], true, false, true),
            0..=511 => Ok(0),
            _ => Err(Error::Invalid),
        }
    }

    /// The caller must switch away and clear every private page first.
    pub fn release<const N: usize>(self, pool: &mut Frames<'_, N>) -> Result<(), Error> {
        for p in self.frames {
            pool.release(p)?;
        }
        Ok(())
    }
}

/// The write ABI accepts data only from the caller's single stack page.
/// The caller supplies its supervisor alias while the task is stopped.
pub fn copy_write(
    page: &[u8; 4096],
    address: u64,
    len: u64,
    out: &mut [u8; MAX_WRITE],
) -> Result<usize, Error> {
    if len == 0 || len > MAX_WRITE as u64 {
        return Err(Error::Invalid);
    }
    validate(
        &[Region {
            start: STACK,
            len: 4096,
            writable: true,
        }],
        address,
        len,
        false,
    )?;
    let offset = (address - STACK) as usize;
    let n = len as usize;
    out[..n].copy_from_slice(&page[offset..offset + n]);
    Ok(n)
}

/// Validate the advertised destination before copying. The caller must keep
/// the user task stopped and exclusively own its writable stack page.
pub fn copy_reply(
    page: &mut [u8; 4096],
    address: u64,
    capacity: u64,
    input: &[u8],
) -> Result<(), Error> {
    if input.is_empty() || capacity > MAX_WRITE as u64 || capacity < input.len() as u64 {
        return Err(Error::Invalid);
    }
    validate(
        &[Region {
            start: STACK,
            len: 4096,
            writable: true,
        }],
        address,
        capacity,
        true,
    )?;
    let start = (address - STACK) as usize;
    page[start..start + input.len()].copy_from_slice(input);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn map(base: u64, n: u64) -> [u8; 40] {
        let mut d = [0; 40];
        d[0] = 7;
        d[8..16].copy_from_slice(&base.to_le_bytes());
        d[24..32].copy_from_slice(&n.to_le_bytes());
        d
    }
    const TEXT: Text = Text {
        start: 0x800000,
        end: 0x810000,
    };
    #[test]
    fn only_a_code_page_and_a_guarded_stack_are_present() {
        let mut bits = [0; 8];
        let mut pool = Frames::<1>::from_uefi(&map(0x100000, 64), 40, &[], &mut bits).unwrap();
        for _ in 0..256 {
            let p = Pages::reserve(&mut pool, 0, TEXT, TEXT.start).unwrap();
            assert_eq!(pool.available(), 64 - SIZE);
            for i in 0..512 {
                assert_eq!(
                    p.leaf(i),
                    Ok(match i {
                        1 => TEXT.start | 5,
                        3 => p.frame(4) | (1 << 63) | 7,
                        _ => 0,
                    })
                );
            }
            assert!(p.leaf(512).is_err());
            p.release(&mut pool).unwrap();
            assert_eq!(pool.available(), 64);
        }
    }

    #[test]
    fn reservation_refuses_conflicts_and_rolls_back() {
        for (addr, count, slot, code) in [
            (0x100000, 4, 0, TEXT.start),
            (0x100000, 16, 1, TEXT.start),
            (0x100000, 16, 0, TEXT.start + 1),
            (0x100000, 16, 0, TEXT.end),
            (TEXT.start - 8192, 16, 0, TEXT.start),
            ((1 << 47) - 4096, 16, 0, TEXT.start),
        ] {
            let mut bits = [0; 8];
            let mut pool = Frames::<1>::from_uefi(&map(addr, count), 40, &[], &mut bits).unwrap();
            assert!(Pages::reserve(&mut pool, slot, TEXT, code).is_err());
            assert_eq!(pool.available(), pool.total());
        }
    }

    #[test]
    fn bad_reply_destinations_never_partially_modify_user_data() {
        let mut page = [0xcc; 4096];
        for (addr, cap) in [
            (0, 4),
            (CODE, 4),
            (STACK, 2),
            (TOP - 4, 5),
            (TOP, 4),
            (u64::MAX - 2, 4),
            (STACK, 65),
        ] {
            assert!(copy_reply(&mut page, addr, cap, b"PING").is_err());
            assert_eq!(page, [0xcc; 4096]);
        }
        copy_reply(&mut page, TOP - 4, 4, b"PING").unwrap();
        assert_eq!(&page[4092..], b"PING");
        assert_eq!(page[4091], 0xcc);
    }

    #[test]
    fn copy_checks_the_entire_interval_before_touching_output() {
        let mut page = [0u8; 4096];
        page[..2].copy_from_slice(b"ok");
        page[4095] = 42;
        let mut out = [0xcc; MAX_WRITE];
        for (addr, len) in [
            (0, 1),
            (u64::MAX - 1, 4),
            (CODE, 1),
            (STACK - 1, 2),
            (TOP - 1, 2),
            (TOP, 1),
            (STACK, 0),
            (STACK, 65),
            (STACK, 1 << 63),
        ] {
            assert!(copy_write(&page, addr, len, &mut out).is_err());
            assert_eq!(out, [0xcc; MAX_WRITE]);
        }
        assert_eq!(copy_write(&page, STACK, 64, &mut out), Ok(64));
        assert_eq!(&out[..2], b"ok");
        assert_eq!(copy_write(&page, TOP - 1, 1, &mut out), Ok(1));
        assert_eq!(out[0], 42);
    }
}
