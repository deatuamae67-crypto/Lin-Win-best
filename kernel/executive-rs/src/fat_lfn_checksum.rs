pub fn checksum(name:&[u8;11])->u8{name.iter().fold(0u8,|s,b|s.rotate_right(1).wrapping_add(*b))} #[test]fn zero(){assert_eq!(checksum(&[0;11]),0);}
