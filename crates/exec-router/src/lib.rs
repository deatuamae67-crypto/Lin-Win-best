#![forbid(unsafe_code)]
#[derive(Debug, PartialEq, Eq)]
pub enum Format { PeX64, ElfX64, Unsupported }

pub fn classify(b: &[u8]) -> Format {
    if b.starts_with(b"MZ") {
        let Some(raw) = b.get(60..64) else { return Format::Unsupported };
        let offset = u32::from_le_bytes(raw.try_into().unwrap()) as usize;
        if offset < 64 { return Format::Unsupported; }
        if let Some(h) = offset.checked_add(6).and_then(|end| b.get(offset..end)) {
            if h == b"PE\0\0\x64\x86" { return Format::PeX64; }
        }
    } else if b.starts_with(b"\x7fELF") && b.len() >= 64
        && b[4..7] == [2,1,1] && b[18..20] == [62,0] {
        return Format::ElfX64;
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
        b[60]=255; assert_eq!(classify(&b),Format::Unsupported);
    }
    #[test] fn elf() {
        let mut b=[0u8;64]; b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01"); b[18]=62;
        assert_eq!(classify(&b),Format::ElfX64);
        b[4]=1; assert_eq!(classify(&b),Format::Unsupported);
    }
}
