pub const fn offset(address:u64)->usize{(address&4095) as usize}
#[test]fn offset_test(){assert_eq!(offset(0x1234),0x234);}