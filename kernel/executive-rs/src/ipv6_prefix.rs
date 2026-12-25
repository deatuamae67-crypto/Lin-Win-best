pub fn contains(net:u128,addr:u128,bits:u8)->bool{if bits>128{return false}if bits==0{return true}let m=u128::MAX<<(128-bits);net&m==addr&m} #[test]fn exact(){assert!(!contains(1,2,128));}
