pub fn encode(index:u16,ldt:bool,rpl:u8)->Option<u16>{if index>=8192||rpl>3{return None}Some((index<<3)|(u16::from(ldt)<<2)|u16::from(rpl))} #[test]fn user(){assert_eq!(encode(3,false,3),Some(27));}
