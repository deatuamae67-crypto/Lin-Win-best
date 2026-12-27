//! Bounded, single-writer kernel heap over caller-owned memory.
//! Metadata lives outside the payload. Blocks are sorted by address, so
//! releasing adjacent blocks coalesces the gap without a second free list.
use crate::Error;
use core::sync::atomic::{AtomicU64, Ordering};

// A handle from a destroyed heap must not select a block in another heap.
// Exhaustion is terminal for new keys, never wrap a stale generation.
static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key(u64);

#[derive(Clone, Copy)]
struct Block {
    owner: u64,
    key: Key,
    start: usize,
    end: usize,
}

const EMPTY: Block = Block {
    owner: 0,
    key: Key(0),
    start: 0,
    end: 0,
};

#[derive(Debug, PartialEq, Eq)]
pub struct Stats {
    pub blocks: usize,
    pub free: usize,
    pub largest: usize,
}

pub struct Heap<'a, const N: usize> {
    bytes: &'a mut [u8],
    live: [Block; N],
    count: usize,
}

impl<'a, const N: usize> Heap<'a, N> {
    pub fn new(storage: &'a mut [u8]) -> Self {
        storage.fill(0);
        Self {
            bytes: storage,
            live: [EMPTY; N],
            count: 0,
        }
    }

    /// First fit with alignment relative to the real address, even for an
    /// unaligned storage slice. Return no token on a failed allocation.
    pub fn allocate(&mut self, owner: u64, len: usize, align: usize) -> Result<Key, Error> {
        if owner == 0 || len == 0 || !align.is_power_of_two() {
            return Err(Error::Invalid);
        }
        if self.count == N || len > self.bytes.len() {
            return Err(Error::Full);
        }
        let base = self.bytes.as_ptr() as usize;
        let mut cursor = 0;
        for i in 0..=self.count {
            let stop = if i < self.count {
                self.live[i].start
            } else {
                self.bytes.len()
            };
            let padding = (base + cursor).wrapping_neg() & (align - 1);
            if padding <= stop - cursor && len <= stop - cursor - padding {
                let key = Key(NEXT
                    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |k| k.checked_add(1))
                    .map_err(|_| Error::Full)?);
                let start = cursor + padding;
                self.live.copy_within(i..self.count, i + 1);
                self.live[i] = Block {
                    owner,
                    key,
                    start,
                    end: start + len,
                };
                self.count += 1;
                return Ok(key);
            }
            if i < self.count {
                cursor = self.live[i].end;
            }
        }
        Err(Error::Full)
    }

    fn index(&self, owner: u64, key: Key) -> Result<usize, Error> {
        let i = self.live[..self.count]
            .iter()
            .position(|b| b.key == key)
            .ok_or(Error::Invalid)?;
        if self.live[i].owner != owner {
            return Err(Error::Denied);
        }
        Ok(i)
    }

    pub fn get(&mut self, owner: u64, key: Key) -> Result<&mut [u8], Error> {
        let b = self.live[self.index(owner, key)?];
        Ok(&mut self.bytes[b.start..b.end])
    }

    pub fn free(&mut self, owner: u64, key: Key) -> Result<(), Error> {
        let i = self.index(owner, key)?;
        let b = self.live[i];
        self.bytes[b.start..b.end].fill(0);
        self.live.copy_within(i + 1..self.count, i);
        self.count -= 1;
        self.live[self.count] = EMPTY;
        Ok(())
    }

    /// Called by the owner at task teardown. Compact survivors in one pass
    /// without moving their data or invalidating their keys.
    pub fn release_owner(&mut self, owner: u64) -> usize {
        let mut keep = 0;
        for i in 0..self.count {
            let block = self.live[i];
            if block.owner == owner {
                self.bytes[block.start..block.end].fill(0);
            } else {
                self.live[keep] = block;
                keep += 1;
            }
        }
        let removed = self.count - keep;
        self.live[keep..self.count].fill(EMPTY);
        self.count = keep;
        removed
    }

    /// One scoped kernel buffer. Both success and error paths return the
    /// allocation. This kernel aborts on panic and does not unwind.
    pub fn with_buffer<T>(
        &mut self,
        owner: u64,
        len: usize,
        align: usize,
        body: impl FnOnce(&mut [u8]) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let key = self.allocate(owner, len, align)?;
        let result = body(self.get(owner, key)?);
        self.free(owner, key)?;
        result
    }

    /// Geometric capacity, before alignment or metadata constraints.
    pub fn stats(&self) -> Stats {
        let mut cursor = 0;
        let mut free = 0;
        let mut largest = 0;
        for b in &self.live[..self.count] {
            let gap = b.start - cursor;
            free += gap;
            largest = largest.max(gap);
            cursor = b.end;
        }
        let tail = self.bytes.len() - cursor;
        Stats {
            blocks: self.count,
            free: free + tail,
            largest: largest.max(tail),
        }
    }
}

impl<const N: usize> Drop for Heap<'_, N> {
    fn drop(&mut self) {
        self.bytes.fill(0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_alignment_and_padding_reuse() {
        let mut data = [0xff; 256];
        let mut h = Heap::<8>::new(&mut data[1..]);
        let a = h.allocate(1, 32, 64).unwrap();
        let addr = h.get(1, a).unwrap().as_ptr() as usize;
        assert_eq!(addr % 64, 0);
        h.get(1, a).unwrap().fill(42);
        let b = h.allocate(1, 1, 1).unwrap();
        assert_eq!(h.get(1, b).unwrap(), &[0]);
        assert!(h.get(1, a).unwrap().iter().all(|n| *n == 42));
        assert_eq!(h.stats().free, 222);
        drop(h);
        assert!(data[1..].iter().all(|n| *n == 0));
        assert_eq!(data[0], 0xff);
    }

    #[test]
    fn owner_access_stale_keys_and_zero_on_reuse() {
        let mut data = [0; 32];
        let mut h = Heap::<2>::new(&mut data);
        let a = h.allocate(1, 32, 1).unwrap();
        h.get(1, a).unwrap().fill(0xa5);
        assert_eq!(h.get(2, a), Err(Error::Denied));
        assert_eq!(h.free(2, a), Err(Error::Denied));
        assert!(h.get(1, a).unwrap().iter().all(|&b| b == 0xa5));
        assert_eq!(h.free(1, a), Ok(()));
        assert_eq!(h.free(1, a), Err(Error::Invalid));
        let b = h.allocate(2, 32, 1).unwrap();
        assert_ne!(a, b);
        assert_eq!(h.get(2, a), Err(Error::Invalid));
        assert_eq!(h.get(2, b).unwrap(), &[0; 32]);
        drop(h);
        let mut h = Heap::<2>::new(&mut data);
        let c = h.allocate(2, 32, 1).unwrap();
        assert_ne!(b, c);
        assert_eq!(h.free(2, b), Err(Error::Invalid));
    }

    #[test]
    fn fragmented_allocations_coalesce_and_survivors_keep_data() {
        let mut data = [0; 256];
        let mut h = Heap::<8>::new(&mut data);
        let a = h.allocate(1, 64, 1).unwrap();
        let b = h.allocate(2, 64, 1).unwrap();
        let c = h.allocate(1, 64, 1).unwrap();
        let d = h.allocate(3, 64, 1).unwrap();
        h.get(2, b).unwrap().fill(7);
        h.get(3, d).unwrap().fill(9);
        assert_eq!(h.allocate(1, 1, 1), Err(Error::Full));
        assert_eq!(h.release_owner(1), 2);
        assert_eq!(h.release_owner(1), 0);
        assert_eq!(h.get(1, a), Err(Error::Invalid));
        assert_eq!(h.get(1, c), Err(Error::Invalid));
        assert_eq!(
            h.stats(),
            Stats {
                blocks: 2,
                free: 128,
                largest: 64
            }
        );
        assert_eq!(h.allocate(1, 65, 1), Err(Error::Full));
        assert_eq!(h.get(2, b).unwrap(), &[7; 64]);
        assert_eq!(h.get(3, d).unwrap(), &[9; 64]);
        h.free(2, b).unwrap();
        let e = h.allocate(4, 192, 1).unwrap();
        assert_eq!(h.get(4, e).unwrap(), &[0; 192]);
        assert_eq!(h.get(3, d).unwrap(), &[9; 64]);
        h.release_owner(3);
        h.release_owner(4);
        assert_eq!(
            h.stats(),
            Stats {
                blocks: 0,
                free: 256,
                largest: 256
            }
        );
    }

    #[test]
    fn invalid_layout_metadata_exhaustion_and_early_error() {
        let mut data = [0; 128];
        let mut h = Heap::<1>::new(&mut data);
        for (owner, len, align) in [(0, 1, 1), (1, 0, 1), (1, 1, 0), (1, 1, 3)] {
            assert_eq!(h.allocate(owner, len, align), Err(Error::Invalid));
        }
        assert_eq!(h.allocate(1, usize::MAX, 1), Err(Error::Full));
        assert_eq!(
            h.allocate(1, 1, 1usize << (usize::BITS - 1)),
            Err(Error::Full)
        );
        let key = h.allocate(1, 1, 1).unwrap();
        assert_eq!(h.allocate(1, 1, 1), Err(Error::Full));
        assert_eq!(h.stats().blocks, 1);
        h.free(1, key).unwrap();
        let r: Result<(), Error> = h.with_buffer(1, 8, 1, |b| {
            b.fill(77);
            Err(Error::Empty)
        });
        assert_eq!(r, Err(Error::Empty));
        assert_eq!(h.stats().blocks, 0);
        h.with_buffer(1, 128, 1, |b| {
            assert_eq!(b, &[0; 128]);
            Ok(())
        })
        .unwrap();
        assert_eq!(h.stats().free, 128);
    }

    #[test]
    fn repeated_fragmentation_and_cleanup() {
        let mut data = [0; 1024];
        let mut h = Heap::<16>::new(&mut data);
        for _ in 0..1024 {
            for i in 0..16 {
                let owner = 1 + i % 3;
                let key = h.allocate(owner, 13 + i as usize, 1 << (i % 5)).unwrap();
                let block = h.get(owner, key).unwrap();
                assert!(block.iter().all(|b| *b == 0));
                block.fill(i as u8 + 1);
            }
            assert_eq!(h.release_owner(2), 5);
            assert_eq!(h.release_owner(3), 5);
            assert_eq!(h.release_owner(1), 6);
            assert_eq!(
                h.stats(),
                Stats {
                    blocks: 0,
                    free: 1024,
                    largest: 1024
                }
            );
        }
    }
}
