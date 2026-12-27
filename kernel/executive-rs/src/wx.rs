//! Permission policy for the independent x64 monitor. Accept the single
//! executable section emitted by the pinned EFI linker and reject ambiguous
//! images. Only identity mappings and the private NX stack are retained.
use crate::Error;
pub const NX: u64 = 1 << 63;
pub const MASK: u64 = 0x000f_ffff_ffff_f000;
const PAGE: u64 = 4096;
const LARGE: u64 = 1 << 7;
const HUGE_PAT: u64 = 1 << 12;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Text {
    pub start: u64,
    pub end: u64,
}

fn word(bytes: &[u8], at: usize) -> Result<u16, Error> {
    Ok(u16::from_le_bytes(
        bytes
            .get(at..at + 2)
            .ok_or(Error::Invalid)?
            .try_into()
            .unwrap(),
    ))
}
fn dword(bytes: &[u8], at: usize) -> Result<u32, Error> {
    Ok(u32::from_le_bytes(
        bytes
            .get(at..at + 4)
            .ok_or(Error::Invalid)?
            .try_into()
            .unwrap(),
    ))
}

impl Text {
    /// Read only the first mapped header page of our own loaded PE32+ image.
    pub fn from_efi(header: &[u8], base: u64, size: u64, entry: u64) -> Result<Self, Error> {
        if header.len() > PAGE as usize
            || !header.starts_with(b"MZ")
            || base == 0
            || base & (PAGE - 1) != 0
            || size < PAGE
            || base.checked_add(size).ok_or(Error::Invalid)? > (1 << 47)
        {
            return Err(Error::Invalid);
        }
        let pe = dword(header, 60)? as usize;
        if pe > header.len() || dword(header, pe)? != 0x4550 || word(header, pe + 4)? != 0x8664 {
            return Err(Error::Invalid);
        }
        let count = word(header, pe + 6)? as usize;
        let opt = pe + 24;
        let bytes = word(header, pe + 20)? as usize;
        let table = opt + bytes;
        let headers = dword(header, opt + 60)? as usize;
        let image_size = u64::from(dword(header, opt + 56)?);
        if count == 0
            || bytes < 112
            || word(header, opt)? != 0x20b
            || word(header, opt + 68)? != 10
            || dword(header, opt + 32)? != 4096
            || image_size > size
            || headers > header.len()
            || table + count * 40 > headers
            || base + u64::from(dword(header, opt + 16)?) != entry
        {
            return Err(Error::Invalid);
        }
        let mut last = PAGE;
        let mut code = None;
        for i in 0..count {
            let at = table + 40 * i;
            let start = u64::from(dword(header, at + 12)?);
            let len = u64::from(dword(header, at + 8)?.max(dword(header, at + 16)?));
            let end = (start + len + PAGE - 1) & !(PAGE - 1);
            let flags = dword(header, at + 36)?;
            if start < last || start & (PAGE - 1) != 0 || end > image_size || len == 0 {
                return Err(Error::Invalid);
            }
            if flags & 0x2000_0000 != 0 {
                if code.is_some()
                    || flags & 0x8000_0000 != 0
                    || !(base + start..base + start + len).contains(&entry)
                {
                    return Err(Error::Denied);
                }
                code = Some(Self {
                    start: base + start,
                    end: base + end,
                });
            }
            last = end;
        }
        code.ok_or(Error::Denied)
    }
}

/// Effective higher-level permissions. Never grant a right denied above a leaf.
#[derive(Clone, Copy)]
pub struct Access {
    pub writable: bool,
    pub executable: bool,
}

impl Access {
    pub const ROOT: Self = Self {
        writable: true,
        executable: true,
    };
    pub fn restrict(self, raw: u64) -> Self {
        Self {
            writable: self.writable && raw & 2 != 0,
            executable: self.executable && raw & NX == 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Leaf(u64),
    Split,
}

/// Validate a present, low identity leaf. Preserve memory type and PAT,
/// discard global/user bits and force every non-code mapping NX.
pub fn protect(text: Text, parent: Access, base: u64, shift: u32, raw: u64) -> Result<Plan, Error> {
    if !matches!(shift, 12 | 21 | 30)
        || raw & 1 == 0
        || (shift != 12 && raw & LARGE == 0)
        || base >= (1 << 47)
        || base & ((1 << shift) - 1) != 0
    {
        return Err(Error::Invalid);
    }
    let pat = if shift == 12 { LARGE } else { HUGE_PAT };
    if raw & MASK & !pat != base {
        return Err(Error::Denied);
    }
    let code = base < text.end && text.start < base + (1 << shift);
    if code && shift > 12 {
        return Ok(Plan::Split);
    }
    let rights = parent.restrict(raw);
    if code && !rights.executable {
        return Err(Error::Denied);
    }
    let attributes = raw & (0x18 | pat) | if shift == 12 { 0 } else { LARGE };
    let flags = if code {
        1
    } else {
        NX | 1 | if rights.writable { 2 } else { 0 }
    };
    Ok(Plan::Leaf(base | attributes | flags))
}

/// Subdivide a validated huge identity leaf and relocate the PAT bit for PTEs.
pub fn child(raw: u64, shift: u32, index: u64) -> Result<u64, Error> {
    if !matches!(shift, 21 | 30) || index >= 512 || raw & (LARGE | 1) != (LARGE | 1) {
        return Err(Error::Invalid);
    }
    let addr = (raw & MASK & !HUGE_PAT) + (index << (shift - 9));
    let pat = if shift == 21 {
        (raw & HUGE_PAT) >> 5
    } else {
        LARGE | (raw & HUGE_PAT)
    };
    Ok(addr | (raw & (NX | 0x1b)) | pat)
}
#[cfg(test)]
mod tests {
    use super::*;
    const CODE: Text = Text {
        start: 0x101000,
        end: 0x103000,
    };
    fn header() -> [u8; 512] {
        let mut h = [0; 512];
        h[..2].copy_from_slice(b"MZ");
        for (off, n) in [
            (60, 64u32),
            (64, 0x4550),
            (68, 0x28664),
            (84, 112),
            (88, 0x20b),
            (104, 0x1100),
            (120, 4096),
            (144, 0x4000),
            (148, 512),
            (156, 10),
            (208, 4100),
            (212, 0x1000),
            (236, 0x60000020),
            (248, 600),
            (252, 0x3000),
            (276, 0xc0000040),
        ] {
            h[off..off + 4].copy_from_slice(&n.to_le_bytes());
        }
        h
    }
    fn parse(h: &[u8]) -> Result<Text, Error> {
        Text::from_efi(h, 0x100000, 0x4000, 0x101100)
    }

    #[test]
    fn loaded_pe_has_one_page_aligned_executable_range() {
        let h = header();
        assert_eq!(parse(&h), Ok(CODE));
        for n in 0..h.len() {
            assert!(parse(&h[..n]).is_err());
        }
        for (off, n) in [
            (236, 0xe0000020u32),
            (236, 0x40000000),
            (252, 0x2000),
            (276, 0x60000020),
            (60, u32::MAX),
            (104, 0x3000),
            (120, 512),
            (144, 0x5000),
            (84, 80),
        ] {
            let mut bad = h;
            bad[off..off + 4].copy_from_slice(&n.to_le_bytes());
            assert!(parse(&bad).is_err());
        }
        assert!(Text::from_efi(&h, u64::MAX - 4095, 0x4000, 0x101100).is_err());
    }

    #[test]
    fn text_is_rx_and_data_is_nx_even_when_firmware_was_wx() {
        for i in 0..512 {
            let addr = i * 4096;
            let Plan::Leaf(pte) = protect(CODE, Access::ROOT, addr, 12, addr | 0x107).unwrap()
            else {
                panic!()
            };
            assert_eq!(pte & MASK, addr);
            assert_eq!(pte & (4 | 0x100), 0);
            assert!(pte & NX != 0 || pte & 2 == 0);
            assert_eq!(pte & NX == 0, (CODE.start..CODE.end).contains(&addr));
        }
    }

    #[test]
    fn refuse_nonidentity_aliases_and_never_relax_parent_permissions() {
        assert_eq!(
            protect(CODE, Access::ROOT, 0, 12, CODE.start | 3),
            Err(Error::Denied)
        );
        assert_eq!(
            protect(CODE, Access::ROOT, 1 << 21, 21, 0x83),
            Err(Error::Denied)
        );
        assert_eq!(
            protect(
                CODE,
                Access::ROOT.restrict(NX | 3),
                CODE.start,
                12,
                CODE.start | 3
            ),
            Err(Error::Denied)
        );
        assert_eq!(
            protect(CODE, Access::ROOT.restrict(1), 0, 12, 3),
            Ok(Plan::Leaf(NX | 1))
        );
        assert_eq!(
            protect(CODE, Access::ROOT, 0, 21, 0x2083),
            Err(Error::Denied)
        );
    }

    #[test]
    fn split_only_around_text_and_keep_pat_and_cache_type() {
        let huge = 0x109b;
        assert_eq!(protect(CODE, Access::ROOT, 0, 30, huge), Ok(Plan::Split));
        let large = child(huge, 30, 0).unwrap();
        assert_eq!(protect(CODE, Access::ROOT, 0, 21, large), Ok(Plan::Split));
        let page = child(large, 21, 257).unwrap();
        assert_eq!(
            protect(CODE, Access::ROOT, CODE.start, 12, page),
            Ok(Plan::Leaf(CODE.start | 0x99))
        );
        let data = child(huge, 30, 1).unwrap();
        assert_eq!(
            protect(CODE, Access::ROOT, 1 << 21, 21, data),
            Ok(Plan::Leaf((1 << 21) | huge | NX))
        );
        assert!(child(huge, 30, 512).is_err());
        assert_eq!(child(0x83, 21, 1).unwrap(), 4099);
    }
}
