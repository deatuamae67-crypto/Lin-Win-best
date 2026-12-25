pub fn valid(a:u64,bits:u32)->bool{if !matches!(bits,48|57){return false}let s=64-bits;(((a<<s) as i64>>s) as u64)==a} #[test]fn hole(){assert!(!valid(1<<48,48));assert!(valid(u64::MAX,48));}
