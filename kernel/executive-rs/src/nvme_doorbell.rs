pub fn offset(q:u16,cq:bool,stride:u8)->Option<u64>{if stride>15{return None}Some(4096+(2*u64::from(q)+u64::from(cq))*(4u64<<stride))} #[test]fn queue(){assert_eq!(offset(1,true,0),Some(4108));}
