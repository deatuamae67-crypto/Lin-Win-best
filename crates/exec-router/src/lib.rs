#![forbid(unsafe_code)]
pub mod route;
pub mod macho;
#[derive(Debug, PartialEq, Eq)]
pub enum Format { PeX86, PeX64, ElfX86, ElfX64, Unsupported }
pub fn classify(b: &[u8]) -> Format {
    if b.starts_with(b"MZ") {
        let Some(raw) = b.get(60..64) else { return Format::Unsupported };
        let offset = u32::from_le_bytes(raw.try_into().unwrap()) as usize;
        if offset < 64 { return Format::Unsupported; }
        match offset.checked_add(6).and_then(|end| b.get(offset..end)) {
            Some(b"PE\0\0\x4c\x01") => return Format::PeX86,
            Some(b"PE\0\0\x64\x86") => return Format::PeX64,
            _ => {}
        }
    } else if b.starts_with(b"\x7fELF") && b.len() >= 52 && b[5..7] == [1,1] {
        match (b[4], &b[18..20]) {
            (1, [3,0]) => return Format::ElfX86,
            (2, [62,0]) if b.len() >= 64 => return Format::ElfX64,
            _ => {}
        }
    }
    Format::Unsupported
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_short() {
        for b in [b"MZ".as_slice(), b"\x7fELF", b""] { assert_eq!(classify(b),Format::Unsupported); }
    }
    #[test] fn pe() {
        let mut b=[0u8;70]; b[..2].copy_from_slice(b"MZ"); b[60]=64;
        b[64..].copy_from_slice(b"PE\0\0\x64\x86");
        assert_eq!(classify(&b),Format::PeX64);
        b[68..].copy_from_slice(&[0x4c,1]);
        assert_eq!(classify(&b),Format::PeX86);
        b[60]=255; assert_eq!(classify(&b),Format::Unsupported);
    }
    #[test] fn elf() {
        let mut b=[0u8;64]; b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01"); b[18]=62;
        assert_eq!(classify(&b),Format::ElfX64);
        b[4]=1; assert_eq!(classify(&b),Format::Unsupported);
        b[18]=3; assert_eq!(classify(&b[..52]),Format::ElfX86);
        assert_eq!(classify(&b[..51]),Format::Unsupported);
        b[5]=2; assert_eq!(classify(&b),Format::Unsupported);
    }
}
