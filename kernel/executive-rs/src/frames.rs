//! Physical ownership for the independent single-core UEFI monitor.
//! Holes in physical address space cost no bitmap bytes. Addresses are never
//! dereferenced here and a frame number does not grant a CPU mapping.
use crate::{pmm::PAGE_SIZE, Error};

const CONVENTIONAL: u32 = 7;
// Runtime, specific purpose, read-only, non-volatile, read/write protected.
const EXCLUDED: u64 = 0x8000_0000_0006_b000;
const MAX_DESCRIPTORS: usize = 4096;

#[derive(Clone, Copy, Default)]
struct Range {
    start: u64,
    end: u64,
}

impl Range {
    fn parse(d: &[u8]) -> Result<(Self, bool), Error> {
        let kind = u32::from_le_bytes(d[0..4].try_into().unwrap());
        let start = u64::from_le_bytes(d[8..16].try_into().unwrap());
        let pages = u64::from_le_bytes(d[24..32].try_into().unwrap());
        let flags = u64::from_le_bytes(d[32..40].try_into().unwrap());
        if start % PAGE_SIZE != 0 || pages == 0 {
            return Err(Error::Invalid);
        }
        let end = pages
            .checked_mul(PAGE_SIZE)
            .and_then(|n| start.checked_add(n))
            .ok_or(Error::Invalid)?;
        Ok((
            Self { start, end },
            kind == CONVENTIONAL && flags & EXCLUDED == 0,
        ))
    }

    fn pages(self) -> u64 {
        (self.end - self.start) / PAGE_SIZE
    }

    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

fn descriptors(map: &[u8], stride: usize) -> Result<core::slice::ChunksExact<'_, u8>, Error> {
    if stride < 40
        || map.is_empty()
        || map.len() % stride != 0
        || map.len() / stride > MAX_DESCRIPTORS
    {
        return Err(Error::Invalid);
    }
    Ok(map.chunks_exact(stride))
}

/// Upper bound for the UEFI loader to reserve before the final memory-map key.
/// Recalculate on every attempt since allocating the bitmap changes the map.
pub fn bitmap_bytes(map: &[u8], stride: usize) -> Result<usize, Error> {
    let mut pages = 0u64;
    for d in descriptors(map, stride)? {
        let (r, usable) = Range::parse(d)?;
        if usable {
            pages = pages.checked_add(r.pages()).ok_or(Error::Invalid)?;
        }
    }
    let bytes = usize::try_from(pages.div_ceil(8)).map_err(|_| Error::Full)?;
    if bytes == 0 || bytes > 64 * 1024 * 1024 {
        return Err(Error::Full);
    }
    Ok(bytes)
}

pub struct Frames<'a, const N: usize> {
    ranges: [Range; N],
    used_ranges: usize,
    bits: &'a mut [u8],
    hint: usize,
    total: usize,
    free: usize,
}

impl<'a, const N: usize> Frames<'a, N> {
    /// Start with everything unavailable. Admit only conventional, writable
    /// regions, exclude page zero and round each (start, byte count) outward.
    pub fn from_uefi(
        map: &[u8],
        stride: usize,
        reserved: &[(u64, u64)],
        bits: &'a mut [u8],
    ) -> Result<Self, Error> {
        if bitmap_bytes(map, stride)? > bits.len() {
            return Err(Error::Full);
        }
        let mut pool = Self {
            ranges: [Range::default(); N],
            used_ranges: 0,
            bits,
            hint: 0,
            total: 0,
            free: 0,
        };
        for (i, d) in descriptors(map, stride)?.enumerate() {
            let (r, usable) = Range::parse(d)?;
            if !usable {
                continue;
            }
            // Never let an overlapping reserved or duplicate descriptor turn
            // the same physical page into one or more allocatable frames.
            for (j, other) in descriptors(map, stride)?.enumerate() {
                if i != j && r.overlaps(Range::parse(other)?.0) {
                    return Err(Error::Invalid);
                }
            }
            pool.push(r)?;
        }
        pool.exclude(0, PAGE_SIZE)?;
        for &(start, bytes) in reserved {
            pool.exclude(start, bytes)?;
        }
        let ranges = &mut pool.ranges[..pool.used_ranges];
        ranges.sort_unstable_by_key(|r| r.start);
        pool.total = ranges.iter().map(|r| r.pages() as usize).sum();
        if pool.total == 0 {
            return Err(Error::Full);
        }
        pool.free = pool.total;
        let size = pool.total.div_ceil(8);
        pool.bits = &mut pool.bits[..size];
        pool.bits.fill(0xff);
        if pool.total % 8 != 0 {
            pool.bits[size - 1] = (1 << (pool.total % 8)) - 1;
        }
        Ok(pool)
    }

    fn push(&mut self, r: Range) -> Result<(), Error> {
        if self.used_ranges == N {
            return Err(Error::Full);
        }
        self.ranges[self.used_ranges] = r;
        self.used_ranges += 1;
        Ok(())
    }

    fn exclude(&mut self, start: u64, bytes: u64) -> Result<(), Error> {
        if bytes == 0 {
            return Ok(());
        }
        let hole = Range {
            start: start / PAGE_SIZE * PAGE_SIZE,
            end: start
                .checked_add(bytes)
                .and_then(|v| v.checked_next_multiple_of(PAGE_SIZE))
                .ok_or(Error::Invalid)?,
        };
        for i in 0..self.used_ranges {
            let r = self.ranges[i];
            if !r.overlaps(hole) {
                continue;
            }
            if r.start < hole.start && hole.end < r.end {
                self.push(Range {
                    start: hole.end,
                    end: r.end,
                })?;
                self.ranges[i].end = hole.start;
            } else if r.start < hole.start {
                self.ranges[i].end = hole.start;
            } else {
                self.ranges[i].start = hole.end.min(r.end);
            }
        }
        Ok(())
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn available(&self) -> usize {
        self.free
    }

    pub fn allocate(&mut self) -> Result<u64, Error> {
        if self.free == 0 {
            return Err(Error::Full);
        }
        while self.bits[self.hint] == 0 {
            self.hint += 1;
        }
        let bit = self.bits[self.hint].trailing_zeros();
        let mut index = (self.hint * 8 + bit as usize) as u64;
        for r in &self.ranges[..self.used_ranges] {
            if index < r.pages() {
                self.bits[self.hint] &= !(1 << bit);
                self.free -= 1;
                return Ok(r.start + index * PAGE_SIZE);
            }
            index -= r.pages();
        }
        Err(Error::Invalid)
    }

    pub fn release(&mut self, address: u64) -> Result<(), Error> {
        if address % PAGE_SIZE != 0 {
            return Err(Error::Invalid);
        }
        let mut offset = 0usize;
        for r in &self.ranges[..self.used_ranges] {
            if address >= r.start && address < r.end {
                let i = offset + ((address - r.start) / PAGE_SIZE) as usize;
                let mask = 1 << (i % 8);
                if self.bits[i / 8] & mask != 0 {
                    return Err(Error::Invalid);
                }
                self.bits[i / 8] |= mask;
                self.hint = self.hint.min(i / 8);
                self.free += 1;
                return Ok(());
            }
            offset += r.pages() as usize;
        }
        Err(Error::Invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const P: u64 = PAGE_SIZE;

    fn add(map: &mut [u8], index: usize, kind: u32, start: u64, pages: u64, flags: u64) {
        let d = &mut map[index * 48..][..48];
        d[0..4].copy_from_slice(&kind.to_le_bytes());
        d[8..16].copy_from_slice(&start.to_le_bytes());
        d[24..32].copy_from_slice(&pages.to_le_bytes());
        d[32..40].copy_from_slice(&flags.to_le_bytes());
    }

    #[test]
    fn holes_reservations_padded_stride_and_high_memory() {
        let high = 1u64 << 36;
        let mut map = [0; 48 * 6];
        add(&mut map, 0, 7, high, 3, 0);
        add(&mut map, 1, 7, 0, 12, 0);
        add(&mut map, 2, 2, 12 * P, 1, 0);
        add(&mut map, 3, 7, 13 * P, 4, 1 << 63);
        add(&mut map, 4, 9, 17 * P, 1, 0);
        add(&mut map, 5, 7, 18 * P, 1, 0x20000);
        let excluded = [(P + 9, 2), (3 * P - 1, 2), (3 * P, 2 * P), (high + P, 1)];
        assert_eq!(bitmap_bytes(&map, 48), Ok(2));
        let mut bits = [0; 2];
        let mut pool = Frames::<12>::from_uefi(&map, 48, &excluded, &mut bits).unwrap();
        assert_eq!(pool.total(), 9);
        for address in [
            5 * P,
            6 * P,
            7 * P,
            8 * P,
            9 * P,
            10 * P,
            11 * P,
            high,
            high + 2 * P,
        ] {
            assert_eq!(pool.allocate(), Ok(address));
        }
        assert_eq!(pool.allocate(), Err(Error::Full));
        for address in [
            0,
            P,
            3 * P,
            5 * P + 1,
            12 * P,
            14 * P,
            high + P,
            high + 3 * P,
        ] {
            assert_eq!(pool.release(address), Err(Error::Invalid));
        }
        assert_eq!(pool.available(), 0);
        pool.release(high + 2 * P).unwrap();
        pool.release(6 * P).unwrap();
        assert_eq!(pool.release(6 * P), Err(Error::Invalid));
        assert_eq!(pool.allocate(), Ok(6 * P));
        assert_eq!(pool.allocate(), Ok(high + 2 * P));
    }

    #[test]
    fn reject_invalid_descriptors_before_use() {
        let mut map = [0; 96];
        add(&mut map, 0, 7, P, 5, 0);
        for (kind, base, n) in [
            (7, 2 * P, 1),
            (6, P, 1),
            (7, 1, 5),
            (7, P, 0),
            (7, u64::MAX - P + 1, 1),
            (7, P, u64::MAX),
        ] {
            add(&mut map, 1, kind, base, n, 0);
            let mut bits = [0x55; 8];
            assert!(Frames::<4>::from_uefi(&map, 48, &[], &mut bits).is_err());
            assert_eq!(bits, [0x55; 8]);
        }
        assert!(bitmap_bytes(&map[..95], 48).is_err());
        assert!(bitmap_bytes(&map, 0).is_err());
        assert!(bitmap_bytes(&map, 32).is_err());
    }

    #[test]
    fn fail_closed_when_reservations_or_storage_do_not_fit() {
        let mut map = [0; 48];
        add(&mut map, 0, 7, P, 10, 0);
        assert!(Frames::<1>::from_uefi(&map, 48, &[(2 * P, 1)], &mut [0; 2]).is_err());
        assert!(Frames::<2>::from_uefi(&map, 48, &[(P, 10 * P)], &mut [0; 2]).is_err());
        assert!(Frames::<2>::from_uefi(&map, 48, &[(u64::MAX, 1)], &mut [0; 2]).is_err());
        assert!(Frames::<2>::from_uefi(&map, 48, &[], &mut [0; 1]).is_err());
    }

    #[test]
    fn exhaustion_and_reuse_beyond_128_pages() {
        let mut map = [0; 48];
        add(&mut map, 0, 7, P, 513, 0);
        let mut bits = [0; 65];
        let mut pool = Frames::<1>::from_uefi(&map, 48, &[], &mut bits).unwrap();
        for _ in 0..32 {
            for i in 1..=513 {
                assert_eq!(pool.allocate(), Ok(i * P));
            }
            assert_eq!(pool.allocate(), Err(Error::Full));
            for i in (1..=513).rev() {
                pool.release(i * P).unwrap();
            }
            assert_eq!(pool.available(), 513);
        }
    }
}
