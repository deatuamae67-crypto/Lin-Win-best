//! Rebuild the lower identity map without writing the firmware's page tables.
//! Entries are visited at most four levels deep. No upper mapping is imported.
use core::ptr;
use linwin_executive::{
    frames::Frames,
    wx::{self, Access, Plan, Text, MASK},
    Error,
};

struct CopyMap<'a, 'b> {
    pool: &'a mut Frames<'b, 256>,
    map: &'a [u8],
    stride: usize,
    text: Text,
    tables: usize,
    code_bytes: u64,
}

#[derive(Clone, Copy)]
enum Source {
    Table(u64),
    Large(u64),
}

impl CopyMap<'_, '_> {
    fn new_table(&mut self) -> Result<u64, Error> {
        if self.tables >= 4096 {
            return Err(Error::Full);
        }
        let addr = self.pool.allocate()?;
        if addr == 0 || addr >= 1 << 47 {
            return Err(Error::Invalid);
        }
        self.tables += 1;
        Ok(addr)
    }

    /// # Safety
    /// The caller owns dst as an unpublished 4 KiB frame. Source page
    /// tables in the final firmware memory map must remain identity mapped.
    unsafe fn copy(
        &mut self,
        src: Source,
        dst: u64,
        start: u64,
        shift: u32,
        access: Access,
    ) -> Result<(), Error> {
        if let Source::Table(address) = src {
            if !super::stack::firmware_table(self.map, self.stride, address) {
                return Err(Error::Denied);
            }
        }
        for index in 0..512u64 {
            let at = start + (index << shift);
            let raw = match src {
                // SAFETY: the aligned source frame passed the descriptor check.
                Source::Table(address) => unsafe {
                    ptr::read_volatile((address as *const u64).add(index as usize))
                },
                Source::Large(leaf) => wx::child(leaf, shift + 9, index)?,
            };
            let entry = if raw & 1 == 0 || (shift == 39 && index >= 256) {
                0
            } else if shift == 12 || raw & 128 != 0 {
                match wx::protect(self.text, access, at, shift, raw)? {
                    Plan::Leaf(pte) => {
                        if pte & wx::NX == 0 {
                            self.code_bytes += 4096;
                        }
                        pte
                    }
                    Plan::Split => {
                        let sub = self.new_table()?;
                        // SAFETY: a validated large identity leaf supplies all
                        // children. new_table returned a distinct reserved frame.
                        unsafe { self.copy(Source::Large(raw), sub, at, shift - 9, access)? }
                        sub | 3
                    }
                }
            } else {
                let sub = self.new_table()?;
                // SAFETY: the callee checks every source frame and fills the
                // entire new frame before we link it into the new parent.
                unsafe {
                    self.copy(
                        Source::Table(raw & MASK),
                        sub,
                        at,
                        shift - 9,
                        access.restrict(raw),
                    )?
                }
                sub | 3
            };
            // SAFETY: index is within a private, exclusively owned frame.
            unsafe { ptr::write_volatile((dst as *mut u64).add(index as usize), entry) };
        }
        Ok(())
    }
}

/// # Safety
/// Run before the first CR3 change. The pool excludes all firmware structures,
/// the executable region, and the fresh root page. Any error is terminal.
pub unsafe fn rebuild(
    pool: &mut Frames<'_, 256>,
    map: &[u8],
    stride: usize,
    root: u64,
    dst: u64,
    text: Text,
) -> Result<(), Error> {
    let mut walk = CopyMap {
        pool,
        map,
        stride,
        text,
        tables: 1,
        code_bytes: 0,
    };
    // SAFETY: the destination is the private, inactive root supplied by enter.
    unsafe { walk.copy(Source::Table(root), dst, 0, 39, Access::ROOT)? }
    if walk.code_bytes != text.end - text.start {
        return Err(Error::Denied);
    }
    Ok(())
}
