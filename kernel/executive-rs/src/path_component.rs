pub fn valid(b:&[u8])->bool{!b.is_empty()&&b.len()<=255&&b!=b"."&&b!=b".."&&!b.iter().any(|&v|matches!(v,0|b'/'|b'\\'))} #[test]fn traversal(){assert!(!valid(b".."));}
