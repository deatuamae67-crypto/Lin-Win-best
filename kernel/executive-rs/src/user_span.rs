pub fn valid(start:u64,len:u64,limit:u64)->bool{len!=0&&start<limit&&start.checked_add(len).map_or(false,|e|e<=limit)} #[test]fn overflow(){assert!(!valid(u64::MAX-1,4,u64::MAX));}
