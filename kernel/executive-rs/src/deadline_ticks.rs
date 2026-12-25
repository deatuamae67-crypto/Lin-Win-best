pub fn expired(now:u64,deadline:u64)->bool{now.wrapping_sub(deadline)<(1u64<<63)} #[test]fn wrap(){assert!(expired(0,u64::MAX));assert!(!expired(u64::MAX,0));}
