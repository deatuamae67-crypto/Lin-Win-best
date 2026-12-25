pub fn before(a:u32,b:u32)->bool{let d=b.wrapping_sub(a);d!=0&&d<0x80000000} #[test]fn wrap(){assert!(before(u32::MAX,0));}
