pub fn next(b:&[u8])->Option<(&[u8],&[u8])>{let n=usize::from(*b.first()?);if n<2||n>b.len(){return None}Some(b.split_at(n))} #[test]fn malformed(){assert!(next(&[1,2]).is_none());}
