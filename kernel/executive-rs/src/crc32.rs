pub fn crc(b:&[u8])->u32{let mut c=!0u32;for &v in b{c^=u32::from(v);for _ in 0..8{c=(c>>1)^(0xedb88320 & 0u32.wrapping_sub(c&1));}}!c} #[test]fn vector(){assert_eq!(crc(b"123456789"),0xcbf43926);}
