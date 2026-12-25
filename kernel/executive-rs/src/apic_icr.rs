pub fn fixed(dest:u8,vector:u8)->Option<u64>{if vector<16{return None}Some((u64::from(dest)<<56)|u64::from(vector))} #[test]fn invalid(){assert_eq!(fixed(1,15),None);}
