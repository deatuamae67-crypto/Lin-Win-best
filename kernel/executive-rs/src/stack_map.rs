//! A supervisor-only high stack for the first four-level address space.
//! The bootstrap path rebuilds the low identity map under the new root.
use crate::{cr3_value, frames::Frames, paging::page_entry, pmm::PAGE_SIZE, Error};

pub const STACK_PAGES: usize = 16;
pub const ROOT_SLOT: usize = 256;
pub const BASE: u64 = 0xffff_8000_0000_0000;
pub const BOTTOM: u64 = BASE + PAGE_SIZE;
pub const TOP: u64 = BOTTOM + STACK_PAGES as u64 * PAGE_SIZE;
pub const TABLES: usize = 4;
pub const IST_PAGES: usize = 4;
pub const IST_BYTES: u64 = IST_PAGES as u64 * PAGE_SIZE;
const IST1_SLOT: usize = STACK_PAGES + 2;
const IST2_SLOT: usize = IST1_SLOT + IST_PAGES + 1;
pub const IST1_TOP: u64 = BASE + IST1_SLOT as u64 * PAGE_SIZE + IST_BYTES;
pub const IST2_TOP: u64 = BASE + IST2_SLOT as u64 * PAGE_SIZE + IST_BYTES;
// A dedicated data frame beyond the second IST guard. Both its identity
// address and this high alias must be writable and non-executable.
const PROBE_SLOT: usize = IST2_SLOT + IST_PAGES + 1;
pub const PROBE: u64 = BASE + PROBE_SLOT as u64 * PAGE_SIZE;
const PROBE_INDEX: usize = TABLES + STACK_PAGES + 2 * IST_PAGES;
const TASK_PAGES: usize = 8;
const FIRST_TASK_SLOT: usize = PROBE_SLOT + 2;
const SECOND_TASK_SLOT: usize = FIRST_TASK_SLOT + TASK_PAGES + 1;
pub const TASK_BYTES: u64 = TASK_PAGES as u64 * PAGE_SIZE;
pub const TASK_TOP: [u64; 2] = [
    BASE + (FIRST_TASK_SLOT + TASK_PAGES) as u64 * PAGE_SIZE,
    BASE + (SECOND_TASK_SLOT + TASK_PAGES) as u64 * PAGE_SIZE,
];
pub const FRAME_COUNT: usize = PROBE_INDEX + 1 + 2 * TASK_PAGES;
const NX: u64 = 1 << 63;

pub struct StackLayout {
    frames: [u64; FRAME_COUNT],
}

impl StackLayout {
    /// Reserve the private root without mutating the original page hierarchy.
    /// Each stack has an unmapped page below and above it.
    pub fn reserve<const N: usize>(pool: &mut Frames<'_, N>, old_slot: u64) -> Result<Self, Error> {
        if old_slot != 0 {
            return Err(Error::Denied);
        }
        if pool.available() < FRAME_COUNT {
            return Err(Error::Full);
        }
        let mut frames = [0; FRAME_COUNT];
        for i in 0..FRAME_COUNT {
            frames[i] = pool.allocate()?;
            // Only low canonical addresses can be reached through the current
            // four-level UEFI identity mapping during table construction.
            if frames[i] == 0 || frames[i] >= (1 << 47) {
                for &frame in &frames[..=i] {
                    pool.release(frame)?;
                }
                return Err(Error::Invalid);
            }
        }
        Ok(Self { frames })
    }

    pub fn physical(&self, index: usize) -> u64 {
        self.frames[index]
    }

    pub fn probe_alias(&self) -> u64 {
        self.frames[PROBE_INDEX]
    }

    pub fn root(&self) -> Result<u64, Error> {
        cr3_value::encode(self.frames[0], 0, false).ok_or(Error::Invalid)
    }

    /// Link each new table to its child. No user bit, writable, NX at every level.
    pub fn branch(&self, depth: usize) -> Result<u64, Error> {
        if depth >= TABLES - 1 {
            return Err(Error::Invalid);
        }
        page_entry(self.frames[depth + 1], true, false, false)
    }

    pub fn leaf(&self, slot: usize) -> Result<u64, Error> {
        if slot >= 512 {
            return Err(Error::Invalid);
        }
        let offset = if (1..=STACK_PAGES).contains(&slot) {
            slot - 1
        } else if (IST1_SLOT..IST1_SLOT + IST_PAGES).contains(&slot) {
            STACK_PAGES + (slot - IST1_SLOT)
        } else if (IST2_SLOT..IST2_SLOT + IST_PAGES).contains(&slot) {
            STACK_PAGES + IST_PAGES + (slot - IST2_SLOT)
        } else if slot == PROBE_SLOT {
            PROBE_INDEX - TABLES
        } else if (FIRST_TASK_SLOT..FIRST_TASK_SLOT + TASK_PAGES).contains(&slot) {
            PROBE_INDEX - TABLES + 1 + (slot - FIRST_TASK_SLOT)
        } else if (SECOND_TASK_SLOT..SECOND_TASK_SLOT + TASK_PAGES).contains(&slot) {
            PROBE_INDEX - TABLES + 1 + TASK_PAGES + (slot - SECOND_TASK_SLOT)
        } else {
            return Ok(0);
        };
        page_entry(self.frames[TABLES + offset], true, false, false)
    }

    pub fn live(&self, root: u64, sp: u64, lower: u64, upper: u64, first: u64, last: u64) -> bool {
        // The processor may set accessed and dirty bits while using the stack.
        let ad = (1 << 5) | (1 << 6);
        root == self.frames[0]
            && (BOTTOM..TOP).contains(&sp)
            && lower == 0
            && upper == 0
            && first & !ad == (self.frames[TABLES] | NX | 3)
            && last & !ad == (self.frames[TABLES + STACK_PAGES - 1] | NX | 3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::page_indices::indices;

    fn map(base: u64, pages: u64) -> [u8; 40] {
        let mut d = [0; 40];
        d[0] = 7;
        d[8..16].copy_from_slice(&base.to_le_bytes());
        d[24..32].copy_from_slice(&pages.to_le_bytes());
        d
    }

    #[test]
    fn guarded_stack_indices_and_permissions() {
        let mut bits = [0; 8];
        let mut pool = Frames::<1>::from_uefi(&map(0x100000, 64), 40, &[], &mut bits).unwrap();
        let layout = StackLayout::reserve(&mut pool, 0).unwrap();
        assert_eq!(pool.available(), 64 - FRAME_COUNT);
        assert_eq!(indices(BASE), Ok([ROOT_SLOT, 0, 0, 0]));
        assert_eq!(indices(TOP - 1), Ok([ROOT_SLOT, 0, 0, STACK_PAGES]));
        assert_eq!(TOP % 16, 0);
        for level in 0..3 {
            assert_eq!(
                layout.branch(level),
                Ok(layout.physical(level + 1) | NX | 3)
            );
        }
        assert!(layout.branch(3).is_err());
        assert_eq!(layout.leaf(0), Ok(0));
        assert_eq!(layout.leaf(STACK_PAGES + 1), Ok(0));
        assert!(layout.leaf(512).is_err());
        let root = layout.root().unwrap();
        let first = layout.leaf(1).unwrap();
        let last = layout.leaf(STACK_PAGES).unwrap();
        for slot in 1..=STACK_PAGES {
            assert_eq!(
                layout.leaf(slot),
                Ok(layout.physical(TABLES + slot - 1) | NX | 3)
            );
        }
        assert!(layout.live(root, TOP - 40, 0, 0, first, last | 96));
        assert!(!layout.live(root, TOP, 0, 0, first, last));
        assert!(!layout.live(root, BASE, 0, 0, first, last));
        assert!(!layout.live(root, TOP - 40, 1, 0, first, last));
        assert!(!layout.live(root, TOP - 40, 0, 1, first, last));
        assert!(!layout.live(root, TOP - 40, 0, 0, first | 4, last));
        assert!(!layout.live(root, TOP - 40, 0, 0, first, last & !NX));
        assert!(!layout.live(root + 4096, TOP - 40, 0, 0, first, last));
    }

    #[test]
    fn emergency_stacks_are_distinct_guarded_and_supervisor_nx() {
        let mut bits = [0; 8];
        let mut pool = Frames::<1>::from_uefi(&map(0x100000, 64), 40, &[], &mut bits).unwrap();
        let layout = StackLayout::reserve(&mut pool, 0).unwrap();
        let mut next = TABLES;
        for slot in 0..512 {
            let entry = layout.leaf(slot).unwrap();
            let addr = BASE + (slot as u64) * PAGE_SIZE;
            if (BOTTOM..TOP).contains(&addr)
                || (IST1_TOP - IST_BYTES..IST1_TOP).contains(&addr)
                || (IST2_TOP - IST_BYTES..IST2_TOP).contains(&addr)
                || addr == PROBE
                || TASK_TOP
                    .iter()
                    .any(|&top| (top - TASK_BYTES..top).contains(&addr))
            {
                assert_eq!(entry, layout.physical(next) | NX | 3);
                next += 1;
            } else {
                assert_eq!(entry, 0);
            }
        }
        assert_eq!(next, FRAME_COUNT);
        assert_eq!(layout.leaf(PROBE_SLOT), Ok(layout.probe_alias() | NX | 3));
        for guard in [
            BASE,
            TOP,
            IST1_TOP,
            IST2_TOP,
            PROBE + PAGE_SIZE,
            TASK_TOP[0],
            TASK_TOP[1],
        ] {
            assert_eq!(layout.leaf(((guard - BASE) / PAGE_SIZE) as usize), Ok(0));
        }
    }

    #[test]
    fn rejected_layouts_do_not_leak_frames() {
        for (base, count, slot) in [
            (0x100000, 64, 1),
            (0x100000, FRAME_COUNT as u64 - 1, 0),
            ((1 << 47) - 4096, 64, 0),
        ] {
            let mut bits = [0; 8];
            let mut pool = Frames::<1>::from_uefi(&map(base, count), 40, &[], &mut bits).unwrap();
            assert!(StackLayout::reserve(&mut pool, slot).is_err());
            assert_eq!(pool.available(), pool.total());
            assert_eq!(pool.allocate(), Ok(base));
        }
    }
}
